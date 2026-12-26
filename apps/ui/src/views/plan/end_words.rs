use crate::api::credit_types::EndReason;
use crate::api::credit_types::PlanOffer;
use crate::api::credit_types::PlanOffers;
use crate::route::Route;
use crate::views::format::format_noun_count;
use crate::views::plan::plan_words::format_bill;
use crate::views::plan::plan_words::format_plan_name;

pub const REASONS: [(EndReason, &str); 4] = [
    (EndReason::HighPrice, "It costs too much"),
    (EndReason::LittleUse, "I do not use it enough"),
    (EndReason::WeakPosts, "The posts are not good enough"),
    (EndReason::MissingPart, "Something is missing"),
];

#[derive(Clone, Debug, PartialEq)]
pub struct StayOffer {
    pub title: String,
    pub line: String,
    pub button: String,
    pub page: Route,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StayState {
    pub can_write: bool,
    pub has_help: bool,
}

fn build_offer(words: [&str; 3], page: Route) -> StayOffer {
    let [title, line, button] = words.map(str::to_string);
    StayOffer {
        title,
        line,
        button,
        page,
    }
}

pub fn find_smaller_plan(offers: &PlanOffers, brands: i64) -> Option<&PlanOffer> {
    let find_cents = |plan| {
        let mut rows = offers.offers.iter();
        rows.find(|offer| Some(offer.plan) == plan)
            .map(|offer| offer.cents)
    };
    let (own, enough) = (find_cents(offers.current)?, find_cents(offers.advice)?);
    let rows = offers.offers.iter().filter(|offer| {
        let has_room = offer.brands >= brands && offer.shops >= offers.competitors;
        has_room && offer.cents < own && offer.cents >= enough
    });
    rows.min_by_key(|offer| offer.cents)
}

pub fn build_smaller_offer(offers: &PlanOffers, offer: &PlanOffer) -> StayOffer {
    let name = format_plan_name(offer.plan);
    let mut rows = offers.offers.iter();
    let own = rows.find(|row| Some(row.plan) == offers.current);
    let bill = |cents| format_bill(cents, &offers.currency);
    let old = own.map(|row| format!(", not {}", bill(row.cents)));
    let old = old.unwrap_or_default();
    let room = format!(
        "{name} has about {} a month",
        format_noun_count(offer.posts, "post")
    );
    let line = if offers.posts_made == 0 {
        room
    } else {
        let posts = format_noun_count(offers.posts_made, "post");
        let since = if offers.free_until.is_some() {
            "in your trial"
        } else {
            "since your last bill"
        };
        format!("You made {posts} {since}. {room}")
    };
    StayOffer {
        title: format!("{name} costs {}{old}", bill(offer.cents)),
        line,
        button: format!("See {name}"),
        page: Route::Plans {},
    }
}

pub fn find_stay_offer(reason: EndReason, state: StayState) -> Option<StayOffer> {
    match reason {
        EndReason::HighPrice => None,
        EndReason::LittleUse => state.can_write.then(|| {
            let words = [
                "Make the posts for one week at once",
                "kilat brings the ideas. You choose the ones that you like",
                "See the ideas",
            ];
            build_offer(words, Route::WeekIdeas {})
        }),
        EndReason::WeakPosts => state.can_write.then(|| {
            let words = [
                "Tell kilat how you sound",
                "Change \u{201c}You sound\u{201d}. The next posts use it",
                "Change how I sound",
            ];
            let from = Route::CancelPlan {}.to_string();
            build_offer(words, Route::OwnBrand { from })
        }),
        EndReason::MissingPart => state.has_help.then(|| {
            let words = [
                "Tell us what is missing",
                "A person reads it, and answers by email",
                "Write to us",
            ];
            let from = Route::CancelPlan {}.to_string();
            build_offer(words, Route::Help { from })
        }),
    }
}

#[cfg(test)]
#[path = "end_words_tests.rs"]
mod tests;
