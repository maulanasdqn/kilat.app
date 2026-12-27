use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use kilat_core::domain::billing::BillingStatus;
use kilat_core::domain::credit::WorkCredits;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::plan_offer::PriceList;
use serde::Serialize;

use super::credits::{find_credits, PlanView};
use super::post_allowance::Allowance;
use super::post_plans::load_shown_zone;
use super::write_stop::WriteStop;
use crate::http::access::WorkspaceMember;
use crate::http::AppState;

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct IdeaWait {
    pub is_closed: bool,
    pub stop: Option<WriteStop>,
    pub work: Vec<WorkCredits>,
    pub opens_at: Option<DateTime<Utc>>,
    pub has_bigger_plan: bool,
    pub has_open_bill: bool,
}

impl IdeaWait {
    pub fn can_add(&self) -> bool {
        let is_over = matches!(self.stop, Some(WriteStop::TrialOver | WriteStop::PlanOver));
        is_over || self.has_bigger_plan || self.has_open_bill
    }
}

fn has_bigger_plan(prices: &PriceList, plan: &PlanView) -> bool {
    let current = plan.subscription.as_ref().map(|paid| paid.plan);
    let mut offers = prices.offers.iter();
    offers.any(|offer| current.is_none_or(|current| prices.is_bigger(offer.plan, current)))
}

fn find_next_credits(plan: &PlanView) -> Option<DateTime<Utc>> {
    let paid = plan.subscription.as_ref()?;
    let is_open = paid.status == BillingStatus::Active && !paid.is_ending;
    is_open.then_some(paid.next_bill_at)
}

async fn load_day_start(
    state: &AppState,
    member: &WorkspaceMember,
    day: NaiveDate,
) -> Result<DateTime<Utc>, DomainError> {
    let zone = load_shown_zone(state, member, None).await?;
    let start = day.and_time(NaiveTime::MIN);
    let local = start.and_local_timezone(zone).earliest();
    Ok(local.map_or_else(|| start.and_utc(), |time| time.with_timezone(&Utc)))
}

pub async fn load_idea_wait(
    state: &AppState,
    member: &WorkspaceMember,
    allowance: &Allowance,
) -> Result<IdeaWait, DomainError> {
    let Some(credits) = find_credits(state, member) else {
        return Ok(IdeaWait {
            is_closed: allowance.is_closed,
            stop: None,
            work: Vec::new(),
            opens_at: Some(load_day_start(state, member, allowance.opens_on).await?),
            has_bigger_plan: false,
            has_open_bill: false,
        });
    };
    let plan = credits.load_view(member.workspace_id).await?;
    let paid = plan.subscription.as_ref();
    let has_open_bill = paid.is_some_and(|paid| paid.status == BillingStatus::PastDue);
    let billing = credits.billing.as_ref().filter(|_| !has_open_bill);
    let line = allowance.credits.as_ref();
    Ok(IdeaWait {
        is_closed: allowance.is_closed,
        stop: line.and_then(|line| line.stop),
        opens_at: find_next_credits(&plan),
        has_bigger_plan: billing.is_some_and(|billing| has_bigger_plan(&billing.prices, &plan)),
        has_open_bill,
        work: plan.work,
    })
}
