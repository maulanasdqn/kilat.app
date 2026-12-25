use async_trait::async_trait;

use super::fake_payment::{add_month, lock, FakePayments};
use crate::domain::billing::{BillingStatus, PaymentProvider, Subscription};
use crate::domain::error::DomainError;
use crate::domain::late_bill::{LateBill, LateBillProvider};
use crate::domain::port::Result;

const NEW_CARD_END: &str = "5555";

#[async_trait]
impl LateBillProvider for FakePayments {
    async fn find_late_bill(&self, current: &Subscription) -> Result<Option<LateBill>> {
        let row = self.load_subscription(&current.subscription_id).await?;
        let is_late = row.status == BillingStatus::PastDue;
        Ok(is_late.then(|| LateBill {
            id: row.subscription_id.clone(),
            cents: self.get_cents(row.plan),
            currency: "usd".to_string(),
            created_at: row.starts_at,
            next_try_at: Some(row.starts_at + chrono::Duration::days(3)),
            url: None,
        }))
    }

    async fn pay_late_bill(&self, bill_id: &str) -> Result<()> {
        if *lock(&self.is_card_refused) {
            let line = "Your bank refused the card.".to_string();
            return Err(DomainError::QuotaExceeded(line));
        }
        let row = self.load_subscription(bill_id).await?;
        let (status, ends_at) = (BillingStatus::Active, add_month(row.starts_at));
        self.save(Subscription {
            status,
            ends_at,
            ..row
        });
        Ok(())
    }

    async fn save_new_card(&self, current: &Subscription) -> Result<Subscription> {
        let row = self.load_subscription(&current.subscription_id).await?;
        let card_end = Some(NEW_CARD_END.to_string());
        *lock(&self.is_card_refused) = false;
        Ok(self.save(Subscription { card_end, ..row }))
    }

    async fn stop_late_plan(&self, current: &Subscription) -> Result<Subscription> {
        if *lock(&self.is_silent) {
            return Err(DomainError::PaymentSilent("No answer.".to_string()));
        }
        let row = self.load_subscription(&current.subscription_id).await?;
        let status = BillingStatus::Ended;
        Ok(self.save(Subscription { status, ..row }))
    }
}
