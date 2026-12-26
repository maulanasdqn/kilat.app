use crate::api::credit_types::PlanKind;
use crate::api::credit_types::PlanMove;
use crate::api::credit_types::PlanOffer;
use crate::api::credit_types::PlanOffers;
use crate::views::dates::format_date;
use crate::views::format::format_count;
use crate::views::format::format_noun_count;
use crate::views::plan::plan_words::format_bill;
use crate::views::plan::plan_words::format_plan_name;

const TWO_WEEKS: i64 = 14;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bill {
    pub rows: Vec<[String; 2]>,
    pub button: String,
}

fn format_day(moment: &str) -> String {
    format_date(moment).unwrap_or_default()
}

pub fn format_people(count: i64) -> String {
    if count == 1 {
        "1 person".to_string()
    } else {
        format!("{count} people")
    }
}

pub fn list_offer_parts(offer: &PlanOffer, has_brands: bool) -> Vec<String> {
    let count = |amount, noun| format_noun_count(amount, noun);
    let mut parts = vec![
        format!("About {} a month", count(offer.posts, "post")),
        count(offer.shops, "competitor"),
        count(offer.channels, "channel"),
        format_people(offer.people),
    ];
    if has_brands {
        parts.push(count(offer.brands, "brand"));
    }
    parts
}

pub fn format_offer_content(offer: &PlanOffer, has_brands: bool) -> String {
    let parts = list_offer_parts(offer, has_brands);
    let (posts, others) = (&parts[0], &parts[1..parts.len() - 1]);
    let last = &parts[parts.len() - 1];
    format!("{posts}. {} and {last}", others.join(", "))
}

pub fn find_brand_plan(offers: &PlanOffers) -> Option<PlanKind> {
    let current = offers.offers.iter();
    let current = current.filter(|offer| offers.current == Some(offer.plan));
    let own = current.map(|offer| offer.brands).max().unwrap_or(1);
    let mut others = offers.offers.iter();
    let wanted = others.find(|offer| offer.brands > own)?;
    Some(wanted.plan)
}

fn has_paid(plan: Option<PlanKind>) -> bool {
    plan.is_some_and(|plan| plan != PlanKind::Trial)
}

pub fn format_days(days: i64) -> String {
    if days == TWO_WEEKS {
        return "two weeks".to_string();
    }
    format_noun_count(days, "day")
}

fn find_offer(offers: &PlanOffers, plan: PlanKind) -> Option<&PlanOffer> {
    offers.offers.iter().find(|offer| offer.plan == plan)
}

pub fn has_room(offers: &PlanOffers, (plan, brands): (PlanKind, i64)) -> bool {
    find_offer(offers, plan).is_none_or(|offer| offer.brands >= brands)
}

pub fn find_roomy_plan(offers: &PlanOffers, brands: i64) -> Option<PlanKind> {
    let advice = offers.advice;
    advice
        .filter(|plan| has_room(offers, (*plan, brands)))
        .or_else(|| {
            let mut others = offers.offers.iter();
            others
                .find(|offer| offer.brands >= brands)
                .map(|offer| offer.plan)
        })
        .or(advice)
}

pub fn format_offer_advice(offers: &PlanOffers, (plan, brands): (PlanKind, i64)) -> Option<String> {
    let offer = find_offer(offers, plan)?;
    if offer.brands < brands {
        let own = format_noun_count(brands, "brand");
        return Some(format!("You have {own}. This plan has {}", offer.brands));
    }
    format_advice(offers, plan)
}

pub fn find_new_credits(offers: &PlanOffers, plan: PlanKind) -> Option<i64> {
    let mut found = offers.offers.iter();
    let offer = found.find(|offer| offer.plan == plan)?;
    (offers.current != Some(plan)).then_some(offer.credits)
}

pub fn format_plans_title(offers: &PlanOffers, for_brand: bool) -> String {
    let wanted = find_brand_plan(offers).filter(|_| for_brand);
    if let Some(offer) = wanted.and_then(|plan| find_offer(offers, plan)) {
        let brands = format_noun_count(offer.brands, "brand");
        return format!("{} has {brands}", format_plan_name(offer.plan));
    }
    if offers.current.is_some() {
        "Change your plan".to_string()
    } else {
        "Keep your posts coming".to_string()
    }
}

fn format_advice(offers: &PlanOffers, plan: PlanKind) -> Option<String> {
    if offers.posts_made == 0 || offers.advice != Some(plan) {
        return None;
    }
    let posts = format_noun_count(offers.posts_made, "post");
    let time = format_days(offers.days);
    let is_smallest = offers
        .offers
        .first()
        .is_some_and(|first| first.plan == plan);
    let end = if is_smallest {
        "so this is enough"
    } else {
        "so you need this plan"
    };
    Some(format!("You made {posts} in {time}, {end}"))
}

pub fn format_offer_line(offers: &PlanOffers) -> String {
    if offers.current.is_some() {
        return "You see the price of today before you pay".to_string();
    }
    match offers.free_until.as_deref().and_then(format_date) {
        Some(day) => format!("Your trial stays free until {day}. The plan starts after it"),
        None if has_paid(offers.last_plan) => {
            "Your plan ended. The new plan starts today".to_string()
        }
        None => "Your trial ended. The plan starts today".to_string(),
    }
}

fn build_today_row(cents: i64, currency: &str) -> [String; 2] {
    ["You pay today".to_string(), format_bill(cents, currency)]
}

fn build_credit_row(credits: i64) -> [String; 2] {
    let label = "New credits today".to_string();
    [label, format_count(credits)]
}

pub fn build_first_bill(offers: &PlanOffers, (offer, is_today): (&PlanOffer, bool)) -> Bill {
    let price = format_bill(offer.cents, &offers.currency);
    let name = format_plan_name(offer.plan);
    let button = if is_today {
        format!("Start {name}")
    } else {
        format!("Continue with {name}")
    };
    let free_until = offers.free_until.as_deref().filter(|_| !is_today);
    let mut rows = match free_until.map(format_day) {
        Some(day) => vec![
            build_today_row(0, &offers.currency),
            [format!("On {day}"), price.clone()],
        ],
        None => vec![
            build_today_row(offer.cents, &offers.currency),
            build_credit_row(offer.credits),
        ],
    };
    rows.push(["Then each month".to_string(), price]);
    let button = format!("{button}, {} today", rows[0][1]);
    Bill { rows, button }
}

pub fn build_move_bill(offers: &PlanOffers, wanted: &PlanMove) -> Bill {
    let mut found = offers.offers.iter().filter(|row| row.plan == wanted.plan);
    let offer = found.next();
    let mut rows = vec![build_today_row(wanted.cents_today, &offers.currency)];
    if let Some(offer) = offer.filter(|_| wanted.is_now) {
        rows.push(build_credit_row(offer.credits));
    }
    let price = offer.map_or(0, |offer| offer.cents);
    rows.push([
        format!("On {}", format_day(&wanted.next_bill_at)),
        format_bill(price, &offers.currency),
    ]);
    let name = format_plan_name(wanted.plan);
    let button = if wanted.is_now && offers.free_until.is_some() {
        format!("Start {name}")
    } else if offers.current == Some(wanted.plan) {
        format!("Go on with {name}")
    } else {
        format!("Move to {name}")
    };
    let button = format!("{button}, {} today", rows[0][1]);
    Bill { rows, button }
}

#[cfg(test)]
#[path = "offer_words_tests.rs"]
mod tests;
