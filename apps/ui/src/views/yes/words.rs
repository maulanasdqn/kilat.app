use crate::api::post_types::Post;
use crate::api::yes_calls::YesStep;
use crate::clock::format_clock;
use crate::views::publish::format_on_day;
use crate::views::publish::join_places;

pub const ASK_LABEL: &str = "Ask for a yes";
const WAITS: &str = "Waits for a yes";
const WAITS_YOU: &str = "Waits for your yes";
const MISSED: &str = "It got no yes in time";

pub fn find_plan_label(must_get_yes: bool) -> &'static str {
    if must_get_yes {
        ASK_LABEL
    } else {
        "Plan it"
    }
}

pub fn format_yes_state(post: &Post, is_owner: bool) -> Option<&'static str> {
    if post.send.is_missed {
        return Some(MISSED);
    }
    match (post.yes_step, is_owner) {
        (YesStep::Waits, true) => Some(WAITS_YOU),
        (YesStep::Waits, false) => Some(WAITS),
        (YesStep::Change, true) => Some("You asked for a change"),
        (YesStep::Change, false) => Some("The owner asks for a change"),
        (YesStep::Given | YesStep::Free, _) => None,
    }
}

pub fn format_place_time(post: &Post) -> String {
    let plan = post.plan.as_ref().map(|plan| join_places(&plan.places));
    let Some(time) = &post.plan_time else {
        return plan.unwrap_or_default();
    };
    let clock = format_clock(&time.time);
    format!("{}, {} {clock}", plan.unwrap_or_default(), time.day)
}

pub fn format_held_line(post: &Post) -> Option<String> {
    let state = format_yes_state(post, false)?;
    Some(format!("{state}. {}", format_place_time(post)))
}

pub fn format_deadline(post: &Post) -> String {
    let time = post.plan_time.as_ref();
    let time = time.map(|time| format!("{} at {}", time.day, format_clock(&time.time)));
    format!("No yes before {}?", time.unwrap_or_default())
}

pub fn format_owner_line(owner: Option<&str>, has_mail: bool) -> String {
    let owner = owner.unwrap_or("The owner");
    if has_mail {
        return format!(
            "{owner} gets an email in some minutes. We email you when the answer is here"
        );
    }
    format!("{owner} reads it in kilat. You see the answer on Home")
}

pub fn format_wish_line(planner: Option<&str>) -> String {
    let planner = planner.unwrap_or("the person who made it");
    format!("We send it to {planner}. The post does not go out before you say yes")
}

pub fn format_yes_line(post: &Post) -> String {
    format!("You said yes: {}", format_place_time(post))
}

pub fn format_yes_end(post: &Post, planner: Option<&str>) -> String {
    let day = post.plan_time.as_ref().map(|time| {
        let clock = format_clock(&time.time);
        format!("{} at {clock}", format_on_day(&time.day))
    });
    let day = day.unwrap_or_default();
    let planner = planner.unwrap_or("The person who made it");
    if post.list_hand_places().is_empty() {
        return format!("Your last post goes out {day}");
    }
    if post.can_remind {
        return format!("{planner} gets a reminder {day}");
    }
    format!("{planner} posts it {day}")
}

pub fn format_asked_title(count: usize) -> String {
    match count {
        1 => "1 post waits for your yes".to_string(),
        count => format!("{count} posts wait for your yes"),
    }
}

pub fn format_asked_end(given: usize, asked: usize) -> &'static str {
    match (given, asked) {
        (0, 0) => "No post waits for your yes",
        (1, 0) => "You said yes to 1 post",
        (_, 0) => "You said yes to all posts",
        _ => "You read all posts",
    }
}

#[cfg(test)]
#[path = "words_tests.rs"]
mod tests;
