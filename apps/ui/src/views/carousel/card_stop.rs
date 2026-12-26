use crate::api::post_types::Allowance;
use crate::api::post_types::WriteStop;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardStop {
    Email,
    Credits,
}

pub fn find_card_stop(allowance: Option<&Allowance>, is_owner: bool) -> Option<CardStop> {
    let credits = allowance.and_then(|allowance| allowance.credits.as_ref())?;
    let is_open = credits.can_pay || !is_owner;
    match credits.stop {
        Some(WriteStop::Email) => Some(CardStop::Email),
        Some(WriteStop::TrialOver | WriteStop::PlanOver) => is_open.then_some(CardStop::Credits),
        Some(WriteStop::Credits) | None if credits.left < credits.carousel => {
            is_open.then_some(CardStop::Credits)
        }
        Some(WriteStop::Credits) | None => None,
    }
}

#[cfg(test)]
#[path = "card_stop_tests.rs"]
mod tests;
