use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::billing_service::BillingService;
use crate::domain::billing::Subscription;
use crate::domain::brand_wait::{build_waits, find_month_start, WaitRules};
use crate::domain::port::Result;

impl BillingService {
    pub(super) async fn save_waits(
        &self,
        workspace_id: Uuid,
        (found, now): (&Subscription, DateTime<Utc>),
    ) -> Result<()> {
        if !found.is_open() {
            return Ok(());
        }
        let since = find_month_start(now);
        let turns = self.waits.list_brand_turns(workspace_id, since).await?;
        let period = self.credits.find_period(workspace_id).await?;
        let period = period.filter(|period| period.plan != found.plan && period.ends_at > now);
        let rules = WaitRules {
            max: self.prices.count_brands(found.plan),
            from: period.map_or(now, |period| period.ends_at),
            now,
        };
        let waits = build_waits(&turns, None, rules);
        self.waits.save_brand_waits(&waits, now).await
    }

    pub async fn update_waits(&self, workspace_id: Uuid) -> Result<()> {
        let Some(open) = self.load_open(workspace_id).await? else {
            return Ok(());
        };
        self.save_waits(workspace_id, (&open, Utc::now())).await
    }
}
