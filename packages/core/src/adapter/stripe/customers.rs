use async_trait::async_trait;
use serde::Deserialize;
use uuid::Uuid;

use super::client::Call;
use super::forms::{build_form, WORKSPACE_KEY};
use super::parse::{IdRow, Rows, SubscriptionRow};
use super::provider::StripeProvider;
use crate::domain::billing::{CustomerProvider, Subscription};
use crate::domain::port::Result;

const CARDS_QUERY: &str = "limit=100&expand[]=data.default_payment_method";

#[derive(Deserialize)]
struct InvoicePaymentRow {
    payment: IntentRow,
}

#[derive(Deserialize)]
struct IntentRow {
    payment_intent: Option<String>,
}

impl StripeProvider {
    async fn list_payments(&self, subscription_id: &str) -> Result<Vec<String>> {
        let path = format!("/invoices?subscription={subscription_id}&status=paid&limit=100");
        let invoices = self.stripe.send::<Rows<IdRow>>(Call::build_read(path));
        let mut found = Vec::new();
        for invoice in invoices.await?.data {
            let path = format!("/invoice_payments?invoice={}&status=paid", invoice.id);
            let rows = self
                .stripe
                .send::<Rows<InvoicePaymentRow>>(Call::build_read(path));
            let rows = rows.await?.data.into_iter();
            found.extend(rows.filter_map(|row| row.payment.payment_intent));
        }
        Ok(found)
    }
}

#[async_trait]
impl CustomerProvider for StripeProvider {
    async fn create_customer(&self, workspace_id: Uuid, email: &str) -> Result<String> {
        let workspace = workspace_id.to_string();
        let mut form = build_form([("email", email)]);
        form.push((format!("metadata[{WORKSPACE_KEY}]"), workspace));
        let once = format!("customer-{workspace_id}");
        let call = Call {
            once: Some(&once),
            ..Call::build_new("/customers", form)
        };
        Ok(self.stripe.send::<IdRow>(call).await?.id)
    }

    async fn save_bill_email(&self, customer_id: &str, email: &str) -> Result<()> {
        let path = format!("/customers/{customer_id}");
        let call = Call::build_new(&path, build_form([("email", email)]));
        self.stripe.send::<IdRow>(call).await?;
        Ok(())
    }

    async fn list_subscriptions(&self, customer_id: &str) -> Result<Vec<Subscription>> {
        let path = format!("/subscriptions?customer={customer_id}&{CARDS_QUERY}");
        let rows = self
            .stripe
            .send::<Rows<SubscriptionRow>>(Call::build_read(path));
        let rows = rows.await?.data.into_iter();
        let prices = &self.config.prices;
        Ok(rows
            .filter_map(|row| row.build_subscription(prices))
            .collect())
    }

    async fn close_checkouts(&self, customer_id: &str) -> Result<()> {
        let path = format!("/checkout/sessions?customer={customer_id}&status=open&limit=100");
        let rows = self.stripe.send::<Rows<IdRow>>(Call::build_read(path));
        for row in rows.await?.data {
            let path = format!("/checkout/sessions/{}/expire", row.id);
            let call = Call::build_new(&path, Vec::new());
            self.stripe.send::<IdRow>(call).await?;
        }
        Ok(())
    }

    async fn stop_extra_plan(&self, subscription_id: &str) -> Result<()> {
        for payment in self.list_payments(subscription_id).await? {
            let once = format!("refund-{payment}");
            let form = build_form([("payment_intent", &payment), ("reason", "duplicate")]);
            let call = Call {
                once: Some(&once),
                ..Call::build_new("/refunds", form)
            };
            self.stripe.send::<IdRow>(call).await?;
        }
        let path = format!("/subscriptions/{subscription_id}");
        self.stripe.send::<IdRow>(Call::build_stop(path)).await?;
        Ok(())
    }
}
