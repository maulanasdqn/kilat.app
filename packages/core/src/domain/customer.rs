use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::billing::BillingStatus;
use super::credit::PlanKind;
use super::port::Result;

pub type TimeSpan = (DateTime<Utc>, DateTime<Utc>);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CustomerStep {
    SignedUp,
    Brand,
    Post,
    Planned,
    Paid,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct NewAccount {
    pub email: Option<String>,
    pub created_at: DateTime<Utc>,
    pub seen_at: Option<DateTime<Utc>>,
    pub trial_ends_at: Option<DateTime<Utc>>,
    pub steps: Vec<CustomerStep>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
pub struct StepCount {
    pub step: CustomerStep,
    pub count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CustomerPlan {
    pub plan: PlanKind,
    pub status: BillingStatus,
    pub created_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub trial_ends_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct MonthWork {
    pub posts: i64,
    pub ai_dollars: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct OwnTeam {
    pub emails: Vec<String>,
    pub catalog_id: Option<Uuid>,
}

#[async_trait]
pub trait CustomerRepository: Send + Sync {
    async fn find_first_account(&self, team: &OwnTeam) -> Result<Option<DateTime<Utc>>>;
    async fn list_new_accounts(&self, team: &OwnTeam, span: TimeSpan) -> Result<Vec<NewAccount>>;
    async fn list_customer_plans(&self, team: &OwnTeam) -> Result<Vec<CustomerPlan>>;
    async fn load_month_work(&self, team: &OwnTeam, span: TimeSpan) -> Result<MonthWork>;
}

impl CustomerStep {
    pub const ALL: [Self; 5] = [
        Self::SignedUp,
        Self::Brand,
        Self::Post,
        Self::Planned,
        Self::Paid,
    ];
}

impl NewAccount {
    pub fn find_last_step(&self) -> CustomerStep {
        let mut done = CustomerStep::ALL.into_iter().skip(1);
        let first_missing = done.position(|step| !self.steps.contains(&step));
        CustomerStep::ALL[first_missing.unwrap_or(CustomerStep::ALL.len() - 1)]
    }

    pub fn is_in_trial(&self, trial_days: i64, now: DateTime<Utc>) -> bool {
        let last = self.created_at + Duration::days(trial_days);
        let is_paid = self.steps.contains(&CustomerStep::Paid);
        !is_paid && self.trial_ends_at.unwrap_or(last) > now
    }
}

impl CustomerPlan {
    pub fn is_open_at(&self, time: DateTime<Utc>) -> bool {
        let is_paid = self.created_at < time && self.trial_ends_at.is_none_or(|end| end <= time);
        match self.status {
            BillingStatus::Active | BillingStatus::PastDue => is_paid,
            BillingStatus::Ended => is_paid && self.ends_at > time,
            BillingStatus::Incomplete => false,
        }
    }
}

pub fn count_steps(accounts: &[NewAccount]) -> Vec<StepCount> {
    let last: Vec<CustomerStep> = accounts.iter().map(NewAccount::find_last_step).collect();
    let rows = CustomerStep::ALL.into_iter().enumerate();
    rows.map(|(position, step)| {
        let later = &CustomerStep::ALL[position..];
        let count = last.iter().filter(|step| later.contains(step)).count();
        StepCount { step, count }
    })
    .collect()
}

pub fn find_biggest_loss(steps: &[StepCount]) -> Option<StepCount> {
    let losses = steps.windows(2).map(|pair| StepCount {
        step: pair[0].step,
        count: pair[0].count - pair[1].count,
    });
    let biggest = losses.rev().max_by_key(|loss| loss.count);
    biggest.filter(|loss| loss.count > 0)
}

#[cfg(test)]
#[path = "customer_tests.rs"]
mod tests;
