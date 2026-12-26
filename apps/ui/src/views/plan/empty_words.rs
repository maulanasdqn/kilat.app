use crate::api::credit_types::PlanKind;
use crate::api::credit_types::PlanOffer;
use crate::api::credit_types::PlanOffers;
use crate::api::credit_types::PlanView;
use crate::views::dates::format_date;
use crate::views::format::format_count;
use crate::views::format::format_noun_count;
use crate::views::plan::plan_words::format_credit_title;
use crate::views::plan::plan_words::format_missing_credits;
use crate::views::plan::plan_words::format_plan_name;

pub fn is_empty(plan: &PlanView) -> bool {
    plan.is_over || plan.credits_left < plan.post_credits
}

pub fn is_short(plan: &PlanView, posts: usize) -> bool {
    let posts = i64::try_from(posts).unwrap_or(i64::MAX);
    plan.posts_left < posts
}

pub fn format_saved_line(posts: usize) -> &'static str {
    match posts {
        0 | 1 => "The idea is saved. You did not pay for anything",
        _ => "Your ideas are saved. You did not pay for anything",
    }
}

pub fn format_empty_title(plan: &PlanView) -> String {
    if plan.is_over {
        return format_credit_title(plan);
    }
    if plan.credits_left >= plan.post_credits {
        let posts = format_noun_count(plan.posts_left, "post");
        let credits = format_noun_count(plan.credits_left, "credit");
        return format!("You have {credits}, about {posts}");
    }
    format_missing_credits(plan.post_credits, plan.credits_left)
}

pub fn format_ideas_title(plan: &PlanView, posts: usize) -> String {
    if posts < 2 || !is_empty(plan) || plan.is_over {
        return format_empty_title(plan);
    }
    let credits = format_noun_count(plan.credits_left, "credit");
    format!("You have {credits} for {posts} ideas")
}

pub fn list_open_offers(plan: &PlanView, offers: &PlanOffers) -> Vec<PlanOffer> {
    let known = offers.offers.iter().find(|row| row.plan == plan.plan);
    let known = known.filter(|_| plan.subscription.is_some());
    let cents = known.map_or(0, |offer| offer.cents);
    let bigger = offers.offers.iter().filter(|offer| offer.cents > cents);
    bigger.cloned().collect()
}

pub fn format_offer_choice(plan: &PlanView, offer: &PlanOffer) -> String {
    let name = format_plan_name(offer.plan);
    let credits = format_count(offer.credits);
    if plan.plan == PlanKind::Trial || plan.subscription.is_none() {
        return format!("Start {name} today, {credits} new credits");
    }
    format!("Move to {name}, {credits} new credits")
}

pub fn format_wait_choice(plan: &PlanView, posts: usize) -> [String; 2] {
    let paid = plan.subscription.as_ref().filter(|paid| !paid.is_ending);
    let next = paid.and_then(|paid| Some((paid, format_date(&paid.next_bill_at)?)));
    let Some((paid, day)) = next else {
        let label = "Do this later".to_string();
        let ideas = if posts > 1 {
            "ideas stay"
        } else {
            "idea stays"
        };
        return [label, format!("The {ideas} in kilat")];
    };
    let credits = format_count(paid.next_credits);
    [
        format!("Wait until {day}"),
        format!("You get {credits} new credits"),
    ]
}

#[cfg(test)]
#[path = "empty_words_tests.rs"]
mod tests;
