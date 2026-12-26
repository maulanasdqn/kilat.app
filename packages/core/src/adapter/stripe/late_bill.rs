use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::Deserialize;

use super::client::Call;
use super::forms::{build_form, CARD_FIELD};
use super::parse::{IdRow, Rows};
use super::provider::StripeProvider;
use crate::domain::billing::{PaymentProvider, Subscription};
use crate::domain::late_bill::{LateBill, LateBillProvider};
use crate::domain::port::Result;

#[derive(Deserialize)]
struct OpenInvoiceRow {
    id: String,
    amount_remaining: i64,
    currency: String,
    #[serde(with = "chrono::serde::ts_seconds")]
    created: DateTime<Utc>,
    #[serde(default, with = "chrono::serde::ts_seconds_option")]
    next_payment_attempt: Option<DateTime<Utc>>,
    hosted_invoice_url: Option<String>,
}

#[derive(Deserialize)]
struct CustomerRow {
    invoice_settings: CardChoice,
}

#[derive(Deserialize)]
struct CardChoice {
    default_payment_method: Option<String>,
}

impl OpenInvoiceRow {
    fn build_bill(self) -> LateBill {
        LateBill {
            id: self.id,
            cents: self.amount_remaining,
            currency: self.currency,
            created_at: self.created,
            next_try_at: self.next_payment_attempt,
            url: self.hosted_invoice_url,
        }
    }
}

impl StripeProvider {
    async fn list_open_bills(&self, id: &str) -> Result<Vec<OpenInvoiceRow>> {
        let path = format!("/invoices?subscription={id}&status=open&limit=100");
        let rows = self
            .stripe
            .send::<Rows<OpenInvoiceRow>>(Call::build_read(path));
        Ok(rows.await?.data)
    }
}

#[async_trait]
impl LateBillProvider for StripeProvider {
    async fn find_late_bill(&self, current: &Subscription) -> Result<Option<LateBill>> {
        let rows = self.list_open_bills(&current.subscription_id).await?;
        let newest = rows.into_iter().max_by_key(|row| row.created);
        Ok(newest.map(OpenInvoiceRow::build_bill))
    }

    async fn pay_late_bill(&self, bill_id: &str) -> Result<()> {
        let call = Call::build_new(&format!("/invoices/{bill_id}/pay"), Vec::new());
        self.stripe.send::<IdRow>(call).await?;
        Ok(())
    }

    async fn save_new_card(&self, current: &Subscription) -> Result<Subscription> {
        let path = format!("/customers/{}", current.customer_id);
        let row = self.stripe.send::<CustomerRow>(Call::build_read(path));
        let card = row.await?.invoice_settings.default_payment_method;
        let id = &current.subscription_id;
        let Some(card) = card else {
            return self.load_subscription(id).await;
        };
        let form = build_form([(CARD_FIELD, &card), ("expand[0]", CARD_FIELD)]);
        self.update(id, Call::build_new("", form)).await
    }

    async fn stop_late_plan(&self, current: &Subscription) -> Result<Subscription> {
        let id = &current.subscription_id;
        if current.is_open() {
            let call = Call::build_stop(format!("/subscriptions/{id}"));
            self.stripe.send::<IdRow>(call).await?;
        }
        for bill in self.list_open_bills(id).await? {
            let call = Call::build_new(&format!("/invoices/{}/void", bill.id), Vec::new());
            self.stripe.send::<IdRow>(call).await?;
        }
        self.load_subscription(id).await
    }
}
