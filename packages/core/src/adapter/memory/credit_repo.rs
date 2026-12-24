use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::lock;
use crate::domain::credit::{
    CreditBook, CreditPeriod, CreditRepository, CreditUse, OwnedPeriod, UseState,
};
use crate::domain::port::Result;

#[derive(Default)]
pub struct MemoryCreditRepository {
    pub periods: Mutex<HashMap<Uuid, CreditPeriod>>,
    uses: Mutex<Vec<CreditUse>>,
}

#[async_trait]
impl CreditRepository for MemoryCreditRepository {
    async fn load_period(&self, workspace_id: Uuid, first: &CreditPeriod) -> Result<CreditPeriod> {
        let mut periods = lock(&self.periods);
        let period = periods.entry(workspace_id);
        Ok(period.or_insert_with(|| first.clone()).clone())
    }

    async fn find_period(&self, workspace_id: Uuid) -> Result<Option<CreditPeriod>> {
        Ok(lock(&self.periods).get(&workspace_id).cloned())
    }

    async fn list_trials(&self, span: (DateTime<Utc>, DateTime<Utc>)) -> Result<Vec<OwnedPeriod>> {
        let periods = lock(&self.periods);
        let is_near = |period: &CreditPeriod| {
            !period.is_paid() && period.ends_at > span.0 && period.ends_at <= span.1
        };
        let rows = periods.iter().filter(|(_, period)| is_near(period));
        let rows = rows.map(|(workspace_id, period)| OwnedPeriod {
            workspace_id: *workspace_id,
            period: period.clone(),
        });
        Ok(rows.collect())
    }

    async fn start_next_period(&self, workspace_id: Uuid, next: &CreditPeriod) -> Result<bool> {
        let mut periods = lock(&self.periods);
        let current = periods.get(&workspace_id);
        let is_new = current.is_none_or(|old| !old.is_paid() || old.starts_at < next.starts_at);
        if is_new {
            periods.insert(workspace_id, next.clone());
        }
        Ok(is_new)
    }

    async fn save_last_moment(&self, period_id: Uuid, open_until: DateTime<Utc>) -> Result<()> {
        let mut periods = lock(&self.periods);
        let found = periods.values_mut().find(|period| period.id == period_id);
        if let Some(period) = found {
            period.open_until = Some(open_until);
        }
        Ok(())
    }

    async fn list_uses(&self, period_id: Uuid) -> Result<Vec<CreditUse>> {
        let uses = lock(&self.uses);
        let found = uses.iter().filter(|row| row.period_id == period_id);
        Ok(found.cloned().collect())
    }

    async fn try_take_credits(&self, workspace_id: Uuid, wanted: &CreditUse) -> Result<bool> {
        let now = Utc::now();
        let period = lock(&self.periods).get(&workspace_id).cloned();
        let Some(period) = period.filter(|period| period.id == wanted.period_id) else {
            return Ok(false);
        };
        let mut uses = lock(&self.uses);
        let own = uses.iter().filter(|row| row.period_id == period.id);
        let book = CreditBook {
            uses: own.cloned().collect(),
            period,
        };
        let is_open = !book.period.is_over(now) && book.count_left(now) >= wanted.amount;
        if is_open {
            uses.push(wanted.clone());
        }
        Ok(is_open)
    }

    async fn save_use_end(&self, use_id: Uuid, is_done: bool) -> Result<()> {
        let mut uses = lock(&self.uses);
        let mut held = uses.iter_mut().filter(|row| row.state == UseState::Held);
        if let Some(row) = held.find(|row| row.id == use_id) {
            let is_used = is_done && row.held_until > Utc::now();
            row.state = if is_used {
                UseState::Used
            } else {
                UseState::Returned
            };
        }
        Ok(())
    }
}
