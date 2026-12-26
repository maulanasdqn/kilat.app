use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::credit::PlanKind;
use super::late_bill::LateBillProvider;
use super::plan_end::PlanEnd;
use super::port::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum BillingStatus {
    Active,
    PastDue,
    Ended,
    Incomplete,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Subscription {
    #[serde(default)]
    pub created_at: DateTime<Utc>,
    pub customer_id: String,
    pub subscription_id: String,
    pub item_id: String,
    pub plan: PlanKind,
    pub status: BillingStatus,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub is_ending: bool,
    pub trial_ends_at: Option<DateTime<Utc>>,
    pub workspace_id: Option<Uuid>,
    pub card_end: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Payment {
    pub subscription_id: String,
    pub plan: PlanKind,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BillingEvent {
    Changed(String),
    Paid(Payment),
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckoutRequest {
    pub workspace_id: Uuid,
    pub plan: PlanKind,
    pub email: String,
    pub customer_id: Option<String>,
    pub trial_ends_at: Option<DateTime<Utc>>,
    pub done_url: String,
    pub back_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checkout {
    pub url: String,
    pub opened: Option<Subscription>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangePrice {
    pub cents: i64,
    pub ends_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
pub struct Invoice {
    pub number: Option<String>,
    pub created_at: DateTime<Utc>,
    pub cents: i64,
    pub currency: String,
    pub is_paid: bool,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum BillingPage {
    Card,
    Company,
}

#[derive(Debug, Clone, Copy)]
pub struct PageLinks<'a> {
    pub back_url: &'a str,
    pub done_url: &'a str,
}

#[async_trait]
pub trait CustomerProvider: Send + Sync {
    async fn create_customer(&self, workspace_id: Uuid, email: &str) -> Result<String>;
    async fn save_bill_email(&self, customer_id: &str, email: &str) -> Result<()>;
    async fn list_subscriptions(&self, customer_id: &str) -> Result<Vec<Subscription>>;
    async fn close_checkouts(&self, customer_id: &str) -> Result<()>;
    async fn stop_extra_plan(&self, subscription_id: &str) -> Result<()>;
}

#[async_trait]
pub trait PaymentProvider: CustomerProvider + LateBillProvider {
    async fn start_checkout(&self, request: &CheckoutRequest) -> Result<Checkout>;
    async fn load_subscription(&self, id: &str) -> Result<Subscription>;
    async fn load_change_price(
        &self,
        current: &Subscription,
        wanted: (PlanKind, DateTime<Utc>),
    ) -> Result<ChangePrice>;
    async fn start_plan_now(
        &self,
        current: &Subscription,
        wanted: (PlanKind, DateTime<Utc>),
    ) -> Result<Subscription>;
    async fn set_next_plan(&self, current: &Subscription, plan: PlanKind) -> Result<Subscription>;
    async fn set_ending(&self, current: &Subscription, is_ending: bool) -> Result<Subscription>;
    async fn list_invoices(&self, customer_id: &str) -> Result<Vec<Invoice>>;
    async fn open_page(
        &self,
        customer_id: &str,
        page: (BillingPage, PageLinks<'_>),
    ) -> Result<String>;
    fn read_event(&self, body: &str, signature: &str) -> Result<BillingEvent>;
}

#[async_trait]
pub trait BillingRepository: Send + Sync {
    async fn find_subscription(&self, workspace_id: Uuid) -> Result<Option<Subscription>>;
    async fn list_late(&self) -> Result<Vec<Subscription>>;
    async fn find_customer(&self, workspace_id: Uuid) -> Result<Option<String>>;
    async fn save_customer(&self, workspace_id: Uuid, customer_id: &str) -> Result<()>;
    async fn find_workspace(&self, subscription_id: &str) -> Result<Option<Uuid>>;
    async fn save_subscription(
        &self,
        workspace_id: Uuid,
        saved: (&Subscription, DateTime<Utc>),
    ) -> Result<()>;
    async fn save_plan_end(&self, end: &PlanEnd) -> Result<()>;
    async fn list_plan_ends(&self, workspace_id: Uuid) -> Result<Vec<PlanEnd>>;
}

impl Subscription {
    pub fn is_in_trial(&self) -> bool {
        self.trial_ends_at
            .is_some_and(|ends_at| self.starts_at < ends_at)
    }

    pub fn is_open(&self) -> bool {
        matches!(self.status, BillingStatus::Active | BillingStatus::PastDue)
    }

    pub fn build_payment(&self) -> Option<Payment> {
        let is_paid = self.status == BillingStatus::Active && !self.is_in_trial();
        is_paid.then(|| Payment {
            subscription_id: self.subscription_id.clone(),
            plan: self.plan,
            starts_at: self.starts_at,
            ends_at: self.ends_at,
        })
    }

    pub fn is_late(&self) -> bool {
        self.status == BillingStatus::PastDue
    }

    pub fn find_last_moment(&self, period_end: DateTime<Utc>, late_days: i64) -> DateTime<Utc> {
        if self.is_open() && !self.is_ending {
            return period_end + Duration::days(late_days);
        }
        period_end
    }
}

#[cfg(test)]
#[path = "billing_tests.rs"]
mod tests;
