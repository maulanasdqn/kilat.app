use serde::{Deserialize, Serialize};

use super::credit::PlanKind;
use super::team::TRIAL_PEOPLE;

const MONTH_DAYS: i64 = 30;
const CENTS: i64 = 100;
pub const TRIAL_BRANDS: i64 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct PlanOffer {
    pub plan: PlanKind,
    pub cents: i64,
    pub credits: i64,
    pub shops: i64,
    pub channels: i64,
    pub people: i64,
    pub brands: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriceList {
    pub currency: String,
    pub offers: Vec<PlanOffer>,
}

pub fn format_money(cents: i64, currency: &str) -> String {
    let (whole, rest) = (cents / CENTS, cents % CENTS);
    let amount = if rest == 0 {
        whole.to_string()
    } else {
        format!("{whole}.{rest:02}")
    };
    if currency == "usd" {
        return format!("${amount}");
    }
    format!("{amount} {}", currency.to_uppercase())
}

impl PriceList {
    pub fn get_offer(&self, plan: PlanKind) -> Option<&PlanOffer> {
        self.offers.iter().find(|offer| offer.plan == plan)
    }

    pub fn is_bigger(&self, wanted: PlanKind, current: PlanKind) -> bool {
        let cents = |plan| self.get_offer(plan).map(|offer| offer.cents);
        cents(wanted) > cents(current)
    }

    pub fn count_brands(&self, plan: PlanKind) -> i64 {
        self.get_offer(plan)
            .map_or(TRIAL_BRANDS, |offer| offer.brands)
    }

    pub fn count_people(&self, plan: PlanKind) -> i64 {
        self.get_offer(plan)
            .map_or(TRIAL_PEOPLE, |offer| offer.people)
    }

    pub fn find_more_brands(&self, count: i64) -> Option<&PlanOffer> {
        self.offers.iter().find(|offer| offer.brands > count)
    }

    pub fn find_advice(&self, used_credits: i64, days: i64) -> Option<PlanKind> {
        let monthly = used_credits * MONTH_DAYS / days.max(1);
        let enough = self.offers.iter().find(|offer| offer.credits >= monthly);
        enough.or(self.offers.last()).map(|offer| offer.plan)
    }
}

#[cfg(test)]
#[path = "plan_offer_tests.rs"]
mod tests;
