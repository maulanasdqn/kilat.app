use async_trait::async_trait;
use chrono::{DateTime, Utc};

use super::client::{Call, StripeClient};
use super::forms::{
    build_checkout_form, build_ending_form, build_next_form, build_page_form, build_preview_form,
    build_upgrade_form,
};
use super::parse::{read_event_row, InvoiceRow, PreviewRow, Rows, SubscriptionRow};
use super::signature::is_signed;
use crate::domain::billing::{
    BillingEvent, BillingPage, ChangePrice, Checkout, CheckoutRequest, Invoice, PaymentProvider,
    Subscription,
};
use crate::domain::credit::PlanKind;
use crate::domain::error::DomainError;
use crate::domain::port::Result;

const CARD_QUERY: &str = "expand[]=default_payment_method";
const MAX_INVOICES: u32 = 24;

#[derive(Clone)]
pub struct StripePrices {
    pub starter: String,
    pub pro: String,
}

#[derive(Clone)]
pub struct StripeConfig {
    pub url: String,
    pub key: String,
    pub hook_secret: String,
    pub prices: StripePrices,
    pub has_tax: bool,
}

pub struct StripeProvider {
    client: StripeClient,
    config: StripeConfig,
}

#[derive(serde::Deserialize)]
struct PageRow {
    url: String,
}

impl StripePrices {
    fn get_price(&self, plan: PlanKind) -> Result<&str> {
        match plan {
            PlanKind::Starter => Ok(&self.starter),
            PlanKind::Pro => Ok(&self.pro),
            PlanKind::Trial => Err(DomainError::InvalidInput(
                "The trial has no price.".to_string(),
            )),
        }
    }

    pub fn find_plan(&self, price: &str) -> Option<PlanKind> {
        let plans = [PlanKind::Starter, PlanKind::Pro].into_iter();
        plans
            .into_iter()
            .find(|plan| self.get_price(*plan).is_ok_and(|own| own == price))
    }
}

fn build_new_call<'a>(path: &str, form: super::client::Form) -> Call<'a> {
    Call {
        path: path.to_string(),
        form: Some(form),
        once: None,
    }
}

fn build_read_call<'a>(path: String) -> Call<'a> {
    Call {
        path,
        form: None,
        once: None,
    }
}

impl StripeProvider {
    pub fn new(config: StripeConfig) -> Result<Self> {
        let client = StripeClient::new(&config.url, &config.key)?;
        Ok(Self { client, config })
    }

    async fn load_changed(&self, call: Call<'_>) -> Result<Subscription> {
        let row = self.client.send::<SubscriptionRow>(call).await?;
        let found = row.build_subscription(&self.config.prices);
        found.ok_or_else(|| DomainError::NotFound("The payment has no plan of kilat.".to_string()))
    }

    async fn update(&self, id: &str, call: Call<'_>) -> Result<Subscription> {
        let path = format!("/subscriptions/{id}");
        self.load_changed(Call { path, ..call }).await
    }
}

#[async_trait]
impl PaymentProvider for StripeProvider {
    async fn start_checkout(&self, request: &CheckoutRequest) -> Result<Checkout> {
        let price = self.config.prices.get_price(request.plan)?;
        let form = build_checkout_form(request, (price, self.config.has_tax), Utc::now());
        let call = build_new_call("/checkout/sessions", form);
        let page = self.client.send::<PageRow>(call).await?;
        Ok(Checkout {
            url: page.url,
            opened: None,
        })
    }

    async fn load_subscription(&self, id: &str) -> Result<Subscription> {
        let path = format!("/subscriptions/{id}?{CARD_QUERY}");
        self.load_changed(build_read_call(path)).await
    }

    async fn load_change_price(
        &self,
        current: &Subscription,
        (plan, at): (PlanKind, DateTime<Utc>),
    ) -> Result<ChangePrice> {
        let price = self.config.prices.get_price(plan)?;
        let form = build_preview_form(current, (price, at));
        let call = build_new_call("/invoices/create_preview", form);
        let row = self.client.send::<PreviewRow>(call).await?;
        let ends_at = row.find_end();
        Ok(ChangePrice {
            cents: row.amount_due,
            ends_at: ends_at
                .ok_or_else(|| DomainError::Upstream("The invoice has no lines.".to_string()))?,
        })
    }

    async fn start_plan_now(
        &self,
        current: &Subscription,
        (plan, at): (PlanKind, DateTime<Utc>),
    ) -> Result<Subscription> {
        let price = self.config.prices.get_price(plan)?;
        let id = &current.subscription_id;
        let once = format!("{id}-{price}-{}", at.timestamp());
        let form = build_upgrade_form(current, (price, at));
        let call = Call {
            once: Some(&once),
            ..build_new_call("", form)
        };
        self.update(id, call).await
    }

    async fn set_next_plan(&self, current: &Subscription, plan: PlanKind) -> Result<Subscription> {
        let price = self.config.prices.get_price(plan)?;
        let call = build_new_call("", build_next_form(current, price));
        self.update(&current.subscription_id, call).await
    }

    async fn set_ending(&self, current: &Subscription, is_ending: bool) -> Result<Subscription> {
        let call = build_new_call("", build_ending_form(is_ending));
        self.update(&current.subscription_id, call).await
    }

    async fn list_invoices(&self, customer_id: &str) -> Result<Vec<Invoice>> {
        let path = format!("/invoices?customer={customer_id}&limit={MAX_INVOICES}");
        let rows = self.client.send::<Rows<InvoiceRow>>(build_read_call(path));
        let rows = rows.await?.data.into_iter();
        Ok(rows.map(InvoiceRow::build_invoice).collect())
    }

    async fn open_page(&self, customer_id: &str, page: (BillingPage, &str)) -> Result<String> {
        let form = build_page_form(customer_id, page);
        let call = build_new_call("/billing_portal/sessions", form);
        Ok(self.client.send::<PageRow>(call).await?.url)
    }

    fn read_event(&self, body: &str, signature: &str) -> Result<BillingEvent> {
        let is_own = is_signed((body, signature), &self.config.hook_secret, Utc::now());
        let event = is_own.then(|| read_event_row(body, &self.config.prices));
        let event = event.ok_or(DomainError::Unauthorized)?;
        event.ok_or_else(|| DomainError::InvalidInput("The event has no type.".to_string()))
    }
}
