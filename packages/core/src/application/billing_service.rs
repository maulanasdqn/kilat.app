use std::sync::Arc;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::domain::billing::{
    BillingEvent, BillingRepository, BillingStatus, Checkout, CheckoutRequest, Payment,
    PaymentProvider, Subscription,
};
use crate::domain::credit::{CreditBook, CreditPeriod, CreditRepository};
use crate::domain::error::DomainError;
use crate::domain::plan_offer::PriceList;
use crate::domain::port::Result;

const HAS_PLAN: &str = "You have a plan. You can move to another plan.";
const MISSING_PLAN: &str = "You have no plan yet.";

pub struct BillingService {
    pub provider: Arc<dyn PaymentProvider>,
    pub subscriptions: Arc<dyn BillingRepository>,
    pub credits: Arc<dyn CreditRepository>,
    pub prices: PriceList,
    pub late_days: i64,
}

pub(super) fn build_refusal(line: &str) -> DomainError {
    DomainError::InvalidInput(line.to_string())
}

impl BillingService {
    pub async fn load_open(&self, workspace_id: Uuid) -> Result<Option<Subscription>> {
        let found = self.subscriptions.find_subscription(workspace_id).await?;
        Ok(found.filter(Subscription::is_open))
    }

    pub async fn get_open(&self, workspace_id: Uuid) -> Result<Subscription> {
        let found = self.load_open(workspace_id).await?;
        found.ok_or_else(|| build_refusal(MISSING_PLAN))
    }

    pub async fn start_checkout(&self, request: CheckoutRequest) -> Result<String> {
        let workspace_id = request.workspace_id;
        if self.load_open(workspace_id).await?.is_some() {
            return Err(build_refusal(HAS_PLAN));
        }
        let Some(customer_id) = self.load_free_customer(&request).await? else {
            return Ok(request.done_url);
        };
        let request = CheckoutRequest {
            customer_id: Some(customer_id),
            ..request
        };
        let Checkout { url, opened } = self.provider.start_checkout(&request).await?;
        if let Some(opened) = opened {
            self.save_paid(workspace_id, &opened).await?;
        }
        Ok(url)
    }

    pub async fn save_event(&self, body: &str, signature: &str) -> Result<()> {
        let (id, payment) = match self.provider.read_event(body, signature)? {
            BillingEvent::Other => return Ok(()),
            BillingEvent::Changed(id) => (id, None),
            BillingEvent::Paid(payment) => (payment.subscription_id.clone(), Some(payment)),
        };
        let read_at = Utc::now();
        let found = match self.provider.load_subscription(&id).await {
            Err(DomainError::NotFound(line)) => {
                tracing::info!(%id, %line, "The payment event is not for kilat.");
                return Ok(());
            }
            found => found?,
        };
        let owner = match found.workspace_id {
            Some(owner) => Some(owner),
            None => self.subscriptions.find_workspace(&id).await?,
        };
        let Some(owner) = owner else {
            tracing::warn!(%id, "The payment event has no workspace.");
            return Ok(());
        };
        if !self.is_first_plan(owner, &found).await? {
            tracing::info!(%id, "The payment event is for a plan that kilat stopped.");
            return Ok(());
        }
        if let Some(payment) = payment {
            self.save_payment(owner, &payment).await?;
        }
        self.save_state(owner, (&found, read_at)).await
    }

    async fn is_first_plan(&self, owner: Uuid, found: &Subscription) -> Result<bool> {
        let known = self.subscriptions.find_subscription(owner).await?;
        let known =
            known.filter(|row| row.is_open() || row.subscription_id == found.subscription_id);
        if known.is_some_and(|row| row.subscription_id == found.subscription_id) {
            return Ok(true);
        }
        let first = self.load_first_plan(&found.customer_id).await?;
        Ok(first.is_none_or(|row| row.subscription_id == found.subscription_id))
    }

    pub(super) async fn save_paid(&self, workspace_id: Uuid, found: &Subscription) -> Result<()> {
        if let Some(payment) = found.build_payment() {
            self.save_payment(workspace_id, &payment).await?;
        }
        self.save_state(workspace_id, (found, Utc::now())).await
    }

    async fn save_payment(&self, workspace_id: Uuid, payment: &Payment) -> Result<()> {
        let offer = self.prices.get_offer(payment.plan);
        let offer = offer.ok_or_else(|| build_refusal(MISSING_PLAN))?;
        let mut next = CreditPeriod {
            id: Uuid::new_v4(),
            plan: payment.plan,
            starts_at: payment.starts_at,
            ends_at: payment.ends_at,
            granted: offer.credits,
            open_until: None,
        };
        let period = self.credits.load_period(workspace_id, &next).await?;
        if period.starts_at < next.starts_at {
            let uses = self.credits.list_uses(period.id).await?;
            next.granted += CreditBook { period, uses }.count_kept(next.starts_at);
        }
        self.credits.start_next_period(workspace_id, &next).await?;
        Ok(())
    }

    pub(super) async fn save_state(
        &self,
        workspace_id: Uuid,
        (found, read_at): (&Subscription, DateTime<Utc>),
    ) -> Result<()> {
        if found.status == BillingStatus::Ended {
            let open = self.load_open(workspace_id).await?;
            if open.is_some_and(|row| row.subscription_id != found.subscription_id) {
                return Ok(());
            }
        }
        let saved = (found, read_at);
        self.subscriptions
            .save_subscription(workspace_id, saved)
            .await?;
        if let Some(period) = self.credits.find_period(workspace_id).await? {
            let last = found.find_last_moment(period.ends_at, self.late_days);
            self.credits.save_last_moment(period.id, last).await?;
        }
        Ok(())
    }

    pub async fn set_ending(&self, workspace_id: Uuid, is_ending: bool) -> Result<()> {
        let current = self.get_open(workspace_id).await?;
        let changed = self.provider.set_ending(&current, is_ending).await?;
        self.save_state(workspace_id, (&changed, Utc::now())).await
    }
}
