use serde::Deserialize;
use serde::Serialize;

use crate::api::credit_types::PlanKind;
use crate::api::credit_types::PlanOffer;

const CURRENCY: &str = "usd";
const CLOSED: &str = "closed";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublicPlans {
    pub trial_days: i64,
    pub currency: String,
    pub offers: Vec<PlanOffer>,
}

fn read_offer(
    (plan, name): (PlanKind, &str),
    read: &impl Fn(&str) -> Option<i64>,
) -> Option<PlanOffer> {
    let read_part = |part: &str| read(&format!("{name}_{part}"));
    let credits = read_part("CREDITS")?;
    Some(PlanOffer {
        plan,
        credits,
        cents: read_part("CENTS")?,
        shops: read_part("SHOPS")?,
        channels: read_part("CHANNELS")?,
        people: read_part("PEOPLE")?,
        brands: read_part("BRANDS").unwrap_or(1),
        posts: credits / read("CREDITS_PER_POST")?,
    })
}

pub fn read_public_plans(read: impl Fn(&str) -> Option<String>) -> Option<PublicPlans> {
    let is_open = read("PLANS_OPEN").as_deref() == Some("true");
    let can_pay = read("PAYMENTS").is_some_and(|way| way != CLOSED);
    if !is_open || !can_pay {
        return None;
    }
    let read_count = |name: &str| {
        let count = read(name)?.parse::<i64>().ok();
        count.filter(|count| *count > 0)
    };
    Some(PublicPlans {
        trial_days: read_count("TRIAL_DAYS")?,
        currency: CURRENCY.to_string(),
        offers: vec![
            read_offer((PlanKind::Starter, "STARTER"), &read_count)?,
            read_offer((PlanKind::Pro, "PRO"), &read_count)?,
        ],
    })
}

#[cfg(test)]
#[path = "public_plans_tests.rs"]
mod tests;
