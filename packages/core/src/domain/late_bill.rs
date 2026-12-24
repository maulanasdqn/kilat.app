use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use uuid::Uuid;

use super::billing::Subscription;
use super::port::Result;

const LAST_HOURS: i64 = 24;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LateBill {
    pub id: String,
    pub cents: i64,
    pub currency: String,
    pub created_at: DateTime<Utc>,
    pub next_try_at: Option<DateTime<Utc>>,
    pub url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LatePlan {
    pub workspace_id: Uuid,
    pub subscription: Subscription,
    pub stops_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LateTurn {
    First,
    Last,
}

#[async_trait]
pub trait LateBillProvider: Send + Sync {
    async fn find_late_bill(&self, current: &Subscription) -> Result<Option<LateBill>>;
    async fn pay_late_bill(&self, bill_id: &str) -> Result<()>;
    async fn save_new_card(&self, current: &Subscription) -> Result<Subscription>;
    async fn stop_late_plan(&self, current: &Subscription) -> Result<Subscription>;
}

impl LatePlan {
    pub fn find_turn(&self, now: DateTime<Utc>) -> Option<LateTurn> {
        if now >= self.stops_at {
            return None;
        }
        if now >= self.stops_at - Duration::hours(LAST_HOURS) {
            return Some(LateTurn::Last);
        }
        Some(LateTurn::First)
    }

    pub fn build_mail_key(&self, turn: LateTurn) -> String {
        let name = match turn {
            LateTurn::First => "first",
            LateTurn::Last => "last",
        };
        let id = &self.subscription.subscription_id;
        let month = self.subscription.starts_at.timestamp();
        format!("late-bill:{id}:{month}:{name}")
    }
}
