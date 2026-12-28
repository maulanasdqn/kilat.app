use std::collections::BTreeMap;

use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::port::Result;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum WorkKind {
    Post,
    Video,
    Carousel,
    Article,
    Email,
    Look,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PlanKind {
    Trial,
    Starter,
    Pro,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UseState {
    Held,
    Used,
    Returned,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreditRules {
    pub post: i64,
    pub video: i64,
    pub carousel: i64,
    pub article: i64,
    pub email: i64,
    pub look: i64,
    pub trial_days: i64,
    pub trial_credits: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreditPeriod {
    pub id: Uuid,
    pub plan: PlanKind,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub granted: i64,
    #[serde(default)]
    pub open_until: Option<DateTime<Utc>>,
    #[serde(default)]
    pub used_before: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreditUse {
    pub id: Uuid,
    pub period_id: Uuid,
    pub work: WorkKind,
    pub amount: i64,
    pub state: UseState,
    pub held_until: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
pub struct WorkCredits {
    pub work: WorkKind,
    pub count: i64,
    pub credits: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreditBook {
    pub period: CreditPeriod,
    pub uses: Vec<CreditUse>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct OwnedPeriod {
    pub workspace_id: Uuid,
    #[serde(flatten)]
    pub period: CreditPeriod,
}

#[async_trait]
pub trait CreditRepository: Send + Sync {
    async fn load_period(&self, workspace_id: Uuid, first: &CreditPeriod) -> Result<CreditPeriod>;
    async fn find_period(&self, workspace_id: Uuid) -> Result<Option<CreditPeriod>>;
    async fn list_trials(&self, span: (DateTime<Utc>, DateTime<Utc>)) -> Result<Vec<OwnedPeriod>>;
    async fn start_next_period(&self, workspace_id: Uuid, next: &CreditPeriod) -> Result<bool>;
    async fn save_last_moment(&self, period_id: Uuid, open_until: DateTime<Utc>) -> Result<()>;
    async fn list_uses(&self, period_id: Uuid) -> Result<Vec<CreditUse>>;
    async fn try_take_credits(&self, workspace_id: Uuid, wanted: &CreditUse) -> Result<bool>;
    async fn save_use_end(&self, use_id: Uuid, is_done: bool) -> Result<()>;
}

impl CreditRules {
    pub fn get_price(&self, work: WorkKind) -> i64 {
        match work {
            WorkKind::Post => self.post,
            WorkKind::Video => self.video,
            WorkKind::Carousel => self.carousel,
            WorkKind::Article => self.article,
            WorkKind::Email => self.email,
            WorkKind::Look => self.look,
        }
    }

    pub fn build_trial(&self, now: DateTime<Utc>) -> CreditPeriod {
        CreditPeriod {
            id: Uuid::new_v4(),
            plan: PlanKind::Trial,
            starts_at: now,
            ends_at: now + Duration::days(self.trial_days),
            granted: self.trial_credits,
            open_until: None,
            used_before: 0,
        }
    }
}

impl CreditPeriod {
    pub fn is_over(&self, now: DateTime<Utc>) -> bool {
        self.open_until.unwrap_or(self.ends_at) <= now
    }

    pub fn is_paid(&self) -> bool {
        self.plan != PlanKind::Trial
    }

    pub fn build_use(
        &self,
        (work, amount): (WorkKind, i64),
        held_until: DateTime<Utc>,
    ) -> CreditUse {
        CreditUse {
            id: Uuid::new_v4(),
            period_id: self.id,
            work,
            amount,
            state: UseState::Held,
            held_until,
        }
    }
}

impl CreditUse {
    pub fn is_counted(&self, now: DateTime<Utc>) -> bool {
        match self.state {
            UseState::Used => true,
            UseState::Held => self.held_until > now,
            UseState::Returned => false,
        }
    }
}

impl CreditBook {
    pub fn count_left(&self, now: DateTime<Utc>) -> i64 {
        let counted = self.uses.iter().filter(|row| row.is_counted(now));
        let used: i64 = counted.map(|row| row.amount).sum();
        (self.period.granted - used).max(0)
    }

    pub fn count_kept(&self, next_start: DateTime<Utc>) -> i64 {
        if self.period.is_paid() && next_start < self.period.ends_at {
            return self.count_left(next_start);
        }
        0
    }

    pub fn list_work(&self, now: DateTime<Utc>) -> Vec<WorkCredits> {
        let mut totals: BTreeMap<WorkKind, (i64, i64)> = BTreeMap::new();
        for row in self.uses.iter().filter(|row| row.is_counted(now)) {
            let total = totals.entry(row.work).or_default();
            total.0 += 1;
            total.1 += row.amount;
        }
        let rows = totals
            .into_iter()
            .map(|(work, (count, credits))| WorkCredits {
                work,
                count,
                credits,
            });
        rows.collect()
    }
}

#[cfg(test)]
#[path = "credit_tests.rs"]
mod tests;
