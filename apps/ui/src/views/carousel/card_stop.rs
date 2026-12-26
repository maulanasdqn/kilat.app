use crate::api::post_types::Allowance;
use crate::api::post_types::CreditLine;
use crate::api::post_types::WriteStop;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardStop {
    Email,
    Credits,
}

pub fn find_card_stop(allowance: Option<&Allowance>, is_owner: bool) -> Option<CardStop> {
    let credits = allowance.and_then(|allowance| allowance.credits.as_ref())?;
    find_work_stop(credits, (credits.carousel, is_owner))
}

pub fn find_article_stop(allowance: Option<&Allowance>, is_owner: bool) -> Option<CardStop> {
    let credits = allowance.and_then(|allowance| allowance.credits.as_ref())?;
    find_work_stop(credits, (credits.article, is_owner))
}

pub fn find_work_stop(credits: &CreditLine, (price, is_owner): (i64, bool)) -> Option<CardStop> {
    let is_open = credits.can_pay || !is_owner;
    match credits.stop {
        Some(WriteStop::Email) => Some(CardStop::Email),
        Some(WriteStop::TrialOver | WriteStop::PlanOver) => is_open.then_some(CardStop::Credits),
        Some(WriteStop::Credits) | None if credits.left < price => {
            is_open.then_some(CardStop::Credits)
        }
        Some(WriteStop::Credits) | None => None,
    }
}

#[cfg(test)]
#[path = "card_stop_tests.rs"]
mod tests;
