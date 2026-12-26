use crate::api::plan_types::PostPlace;
use crate::api::plan_types::PostWeek;
use crate::api::post_types::Post;
use crate::clock::format_clock;
use crate::views::publish::format_moment;
use crate::views::publish::format_on_day;
use crate::views::publish::join_places;

const ONLY_REMINDERS: &str = "kilat sends nothing else here: no news and no offers";

pub fn format_message_title(places: &[PostPlace]) -> String {
    if places.is_empty() {
        return "Time to post on Instagram".to_string();
    }
    format!("Time to post on {}", join_places(places))
}

pub fn format_plan_time(post: &Post) -> String {
    let time = post.plan_time.as_ref();
    time.map(|time| format_clock(&time.time))
        .unwrap_or_default()
}

pub fn format_plan_places(post: &Post) -> String {
    let moment = post.plan_time.as_ref().map(format_moment);
    let places = post.plan.as_ref().map(|plan| join_places(&plan.places));
    format!(
        "{} on {}",
        moment.unwrap_or_default(),
        places.unwrap_or_default()
    )
}

pub fn find_next_post(week: &PostWeek) -> Option<&Post> {
    let planned = week.days.iter().flat_map(|day| &day.planned);
    let mut by_hand = planned.filter(|post| !post.is_due && !post.list_hand_places().is_empty());
    by_hand.next()
}

pub fn format_first_text(post: Option<&Post>) -> String {
    let Some(time) = post.and_then(|post| post.plan_time.as_ref()) else {
        return ONLY_REMINDERS.to_string();
    };
    let day = format_on_day(&time.day);
    let clock = format_clock(&time.time);
    format!("Your next post is {day} at {clock}. {ONLY_REMINDERS}")
}

#[cfg(test)]
#[path = "words_tests.rs"]
mod tests;
