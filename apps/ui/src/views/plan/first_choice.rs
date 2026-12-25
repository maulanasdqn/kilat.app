use crate::api::credit_types::PlanKind;
use crate::api::credit_types::PlanOffers;
use crate::views::plan::offer_words::find_brand_plan;
use crate::views::plan::offer_words::find_roomy_plan;

fn find_larger_plan(offers: &PlanOffers, current: PlanKind) -> Option<PlanKind> {
    let own = offers.offers.iter().find(|offer| offer.plan == current);
    let cents = own.map_or(0, |offer| offer.cents);
    let larger = offers.offers.iter().filter(|offer| offer.cents > cents);
    larger
        .min_by_key(|offer| offer.cents)
        .map(|offer| offer.plan)
}

pub fn find_first_choice(offers: &PlanOffers, (for_brand, brands): (bool, i64)) -> PlanKind {
    if let Some(plan) = find_brand_plan(offers).filter(|_| for_brand) {
        return plan;
    }
    let first = match offers.current {
        Some(current) if offers.is_ending => Some(current),
        Some(current) => find_larger_plan(offers, current).or(Some(current)),
        None => find_roomy_plan(offers, brands),
    };
    first.unwrap_or(PlanKind::Starter)
}

#[cfg(test)]
#[path = "first_choice_tests.rs"]
mod tests;
