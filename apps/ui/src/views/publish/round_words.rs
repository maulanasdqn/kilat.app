use crate::api::plan_types::PostPlace;
use crate::api::plan_types::PostedTurn;
use crate::api::post_types::Post;
use crate::views::publish::plan_words::format_moment;
use crate::views::publish::plan_words::format_on_day;

const TODAY: &str = "today";
const IN_WEEK: &str = "You find it in Publish, on the day it went out";

pub fn list_hand_turns(post: &Post) -> Vec<&PostedTurn> {
    let rows = post.round.iter();
    rows.filter(|row| !row.is_auto).collect()
}

pub fn format_turn_title(post: &Post, place: PostPlace) -> String {
    let name = place.get_name();
    if !list_hand_turns(post).is_empty() {
        return format!("Now post on {name}");
    }
    if post.is_due {
        format!("Time to post on {name}")
    } else {
        format!("Post on {name}")
    }
}

pub fn format_turn_line(post: &Post) -> String {
    let done = list_hand_turns(post).len();
    if done == 0 {
        let when = post.plan_time.as_ref().map(format_moment);
        return format!("Planned: {}", when.unwrap_or_default());
    }
    let count = done + post.list_hand_places().len();
    let verb = if done == 1 { "is" } else { "are" };
    format!("{done} of {count} {verb} done")
}

pub fn format_turn_day(turn: &PostedTurn) -> String {
    let sender = if turn.is_auto { "kilat" } else { "You" };
    format!("{sender} posted it {}", format_on_day(&turn.local.day))
}

pub fn can_add_numbers(turn: &PostedTurn) -> bool {
    !turn.is_auto && turn.local.day != TODAY && !turn.turn.is_empty()
}

pub fn format_out_line(post: &Post, has_results: bool) -> &'static str {
    let turns = list_hand_turns(post);
    let is_new = turns.iter().any(|turn| turn.local.day == TODAY);
    if has_results && is_new {
        "Tomorrow we ask you how it did"
    } else {
        IN_WEEK
    }
}

pub fn format_quiet_week(place: i32) -> String {
    let span = if place == 0 { " this week" } else { "" };
    format!("No post goes out{span}")
}

pub fn format_saved_day(post: &Post, place: PostPlace) -> String {
    let name = place.get_name();
    let mut places = post.plan.iter().flat_map(|plan| &plan.places);
    if places.any(|planned| *planned == place) {
        format!("{name} is in your plan again")
    } else {
        "The day is saved".to_string()
    }
}

#[cfg(test)]
#[path = "round_words_tests.rs"]
mod tests;
