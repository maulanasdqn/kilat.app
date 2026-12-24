use serde::{Deserialize, Serialize};

use super::credit::PlanKind;

const MONTH_DAYS: i64 = 30;
const CENTS: i64 = 100;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct PlanOffer {
    pub plan: PlanKind,
    pub cents: i64,
    pub credits: i64,
    pub shops: i64,
    pub channels: i64,
    pub people: i64,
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

    pub fn find_advice(&self, used_credits: i64, days: i64) -> Option<PlanKind> {
        let monthly = used_credits * MONTH_DAYS / days.max(1);
        let enough = self.offers.iter().find(|offer| offer.credits >= monthly);
        enough.or(self.offers.last()).map(|offer| offer.plan)
    }
}

#[cfg(test)]
#[path = "plan_offer_tests.rs"]
mod tests;
