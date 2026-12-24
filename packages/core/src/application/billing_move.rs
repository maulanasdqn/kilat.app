use chrono::{DateTime, SubsecRound, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::billing_service::{build_refusal, BillingService};
use crate::domain::billing::{BillingStatus, Subscription};
use crate::domain::credit::{CreditPeriod, PlanKind};
use crate::domain::port::Result;

const OLD_CARD: &str = "Your last payment did not work. Use another card first.";
const OLD_PRICE: &str = "This price is old. Look at the new price, then try again.";
const SHOWN_MINUTES: i64 = 60;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct PlanMove {
    pub plan: PlanKind,
    pub cents_today: i64,
    pub at: DateTime<Utc>,
    pub next_bill_at: DateTime<Utc>,
    pub is_now: bool,
}

impl BillingService {
    pub async fn load_move(
        &self,
        workspace_id: Uuid,
        (plan, is_today): (PlanKind, bool),
    ) -> Result<PlanMove> {
        let current = self.get_open(workspace_id).await?;
        let period = self.credits.find_period(workspace_id).await?;
        self.build_move(
            (&current, period.as_ref()),
            (plan, Utc::now().trunc_subsecs(0), is_today),
        )
        .await
    }

    async fn build_move(
        &self,
        (current, period): (&Subscription, Option<&CreditPeriod>),
        (plan, at, is_today): (PlanKind, DateTime<Utc>, bool),
    ) -> Result<PlanMove> {
        if current.status == BillingStatus::PastDue {
            return Err(build_refusal(OLD_CARD));
        }
        let paid = period.filter(|period| period.is_paid());
        let is_now = match paid {
            Some(period) => self.prices.is_bigger(plan, period.plan),
            None => is_today && current.is_in_trial(),
        };
        if !is_now {
            return Ok(PlanMove {
                plan,
                cents_today: 0,
                at,
                next_bill_at: current.ends_at,
                is_now,
            });
        }
        let wanted = (plan, at);
        let price = self.provider.load_change_price(current, wanted).await?;
        Ok(PlanMove {
            plan,
            cents_today: price.cents,
            at,
            next_bill_at: price.ends_at,
            is_now,
        })
    }

    pub async fn start_move(&self, workspace_id: Uuid, wanted: &PlanMove) -> Result<()> {
        let age = (Utc::now() - wanted.at).num_minutes();
        if !(0..SHOWN_MINUTES).contains(&age) {
            return Err(build_refusal(OLD_PRICE));
        }
        let current = self.get_open(workspace_id).await?;
        let period = self.credits.find_period(workspace_id).await?;
        let own = (&current, period.as_ref());
        let fresh = self.build_move(own, (wanted.plan, wanted.at, wanted.is_now));
        let fresh = fresh.await?;
        if (fresh.cents_today, fresh.is_now) != (wanted.cents_today, wanted.is_now) {
            return Err(build_refusal(OLD_PRICE));
        }
        if !fresh.is_now {
            let changed = self.provider.set_next_plan(&current, fresh.plan).await?;
            return self.save_state(workspace_id, (&changed, Utc::now())).await;
        }
        let now = (fresh.plan, fresh.at);
        let changed = self.provider.start_plan_now(&current, now).await?;
        self.save_paid(workspace_id, &changed).await
    }
}
