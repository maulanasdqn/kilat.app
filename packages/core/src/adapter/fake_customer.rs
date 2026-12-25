use async_trait::async_trait;
use uuid::Uuid;

use super::fake_payment::{lock, FakePayments};
use crate::domain::billing::{BillingStatus, CustomerProvider, PaymentProvider, Subscription};
use crate::domain::port::Result;

#[async_trait]
impl CustomerProvider for FakePayments {
    async fn create_customer(&self, workspace_id: Uuid, _email: &str) -> Result<String> {
        Ok(format!("cus_{workspace_id}"))
    }

    async fn save_bill_email(&self, customer_id: &str, email: &str) -> Result<()> {
        lock(&self.bill_emails).insert(customer_id.to_string(), email.to_string());
        Ok(())
    }

    async fn list_subscriptions(&self, customer_id: &str) -> Result<Vec<Subscription>> {
        Ok(self.list_rows(customer_id))
    }

    async fn close_checkouts(&self, _customer_id: &str) -> Result<()> {
        Ok(())
    }

    async fn stop_extra_plan(&self, subscription_id: &str) -> Result<()> {
        let status = BillingStatus::Ended;
        let row = self.load_subscription(subscription_id).await?;
        self.save(Subscription { status, ..row });
        Ok(())
    }
}
