use crate::api::credit_types::PlanOffer;
use crate::api::public_plans::PublicPlans;
use crate::views::format::format_noun_count;

const MISSING_PLANS_LINE: &str = "You need no card";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub title: String,
    pub answer: String,
}

pub fn format_trial_line(plans: Option<&PublicPlans>) -> String {
    let days = plans.map(|plans| format_noun_count(plans.trial_days, "day"));
    match days {
        Some(days) => format!("{days} free. No card."),
        None => MISSING_PLANS_LINE.to_string(),
    }
}

pub fn format_offer_posts(offer: &PlanOffer) -> String {
    let posts = format_noun_count(offer.posts, "post");
    format!("About {posts} a month")
}

fn format_people(count: i64) -> String {
    if count == 1 {
        "alone".to_string()
    } else {
        format!("with {count} people")
    }
}

pub fn format_offer_limits(offer: &PlanOffer) -> String {
    let shops = format_noun_count(offer.shops, "competitor");
    let channels = format_noun_count(offer.channels, "channel");
    let people = format_people(offer.people);
    format!("Follow {shops}, post to {channels}, and work {people}")
}

pub fn list_questions(plans: Option<&PublicPlans>, is_writer_open: bool) -> Vec<Question> {
    let build = |title: String, answer: &str| Question {
        title,
        answer: answer.to_string(),
    };
    let mut rows = Vec::new();
    if let Some(plans) = plans {
        let days = format_noun_count(plans.trial_days, "day");
        rows.push(build(
            format!("What do I pay after {days}?"),
            "Nothing, if you choose no plan. We have no card from you, so no bill can come. \
             Your posts stay.",
        ));
        rows.push(build(
            "How do I stop a plan?".to_string(),
            "Cancel it yourself in kilat, in two taps. It works until the end of the month that \
             you paid for.",
        ));
    }
    if is_writer_open {
        rows.push(build(
            "Do you need my Instagram login?".to_string(),
            "No. You post from your own phone, so nobody else gets into your account.",
        ));
    }
    rows
}

#[cfg(test)]
#[path = "price_words_tests.rs"]
mod tests;
