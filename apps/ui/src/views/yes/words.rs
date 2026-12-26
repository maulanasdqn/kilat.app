use crate::api::post_types::Post;
use crate::api::yes_calls::AskedPost;
use crate::api::yes_calls::YesStep;
use crate::clock::format_clock;
use crate::views::publish::format_on_day;
use crate::views::publish::join_places;

pub const ASK_LABEL: &str = "Ask for a yes";
pub const LABEL: &str = "Plan it with no yes";
const WAITS: &str = "Waits for a yes";
const WAITS_YOU: &str = "Waits for your yes";
const MAKER: &str = "the person who made it";
const NEEDS_YOU: &str = "This post needs you first";
const MISSED: &str = "It got no yes in time";

pub fn find_plan_label(must_get_yes: bool) -> &'static str {
    if must_get_yes {
        ASK_LABEL
    } else {
        "Plan it"
    }
}

pub fn format_change(post: &Post, is_owner: bool) -> String {
    match post.find_guest() {
        Some(guest) => format!("{guest} asks for a change"),
        None if is_owner => "You asked for a change".to_string(),
        None => "The owner asks for a change".to_string(),
    }
}

pub fn format_yes_state(post: &Post, is_owner: bool) -> Option<String> {
    if post.send.is_missed {
        return Some(MISSED.to_string());
    }
    match (post.yes_step, is_owner) {
        (YesStep::Waits, _) if post.has_open_claim() => Some(NEEDS_YOU.to_string()),
        (YesStep::Waits, true) => Some(WAITS_YOU.to_string()),
        (YesStep::Waits, false) => Some(WAITS.to_string()),
        (YesStep::Change, _) => Some(format_change(post, is_owner)),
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

pub fn format_planned_line(post: &Post) -> String {
    let line = format_place_time(post);
    if post.send.is_missed {
        return format!("Planned for {line}");
    }
    line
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

pub fn format_owner_line(readers: &[String], has_mail: bool) -> String {
    let owner = readers.first().map_or("The owner", String::as_str);
    let rest = readers.len().saturating_sub(1);
    if !has_mail {
        return format!("{owner} reads it in kilat. You see the answer on Home");
    }
    let end = "in some minutes. We email you when the answer is here";
    match (rest, readers.last()) {
        (1, Some(guest)) => format!("{owner} and {guest} get an email {end}"),
        (0, _) => format!("{owner} gets an email {end}"),
        _ => format!("{owner} and {rest} others get an email {end}"),
    }
}

pub fn format_open_title(readers: &[String]) -> String {
    match readers {
        [reader] => format!("{LABEL} of {reader}?"),
        _ => format!("{LABEL}?"),
    }
}

pub fn format_made_line(row: &AskedPost) -> Option<String> {
    let maker = row.maker.as_ref()?;
    if row.is_own {
        let action = if row.is_changed() { "changed" } else { "made" };
        return Some(format!("You {action} it"));
    }
    let noun = row.post.get_noun();
    Some(match (row.is_changed(), row.is_yours) {
        (false, _) => format!("{maker} made it"),
        (true, true) => format!("{maker} changed your {noun}"),
        (true, false) => format!("{maker} changed this {noun}"),
    })
}

pub fn format_wish_line(row: &AskedPost) -> String {
    let maker = row.maker.as_deref().unwrap_or(MAKER);
    let noun = row.post.get_noun();
    format!("We send it to {maker}. The {noun} does not go out before you say yes")
}

pub fn format_yes_line(post: &Post) -> String {
    format!("You said yes: {}", format_place_time(post))
}

fn format_moment(post: &Post) -> String {
    let day = post.plan_time.as_ref().map(|time| {
        let clock = format_clock(&time.time);
        format!("{} at {clock}", format_on_day(&time.day))
    });
    day.unwrap_or_default()
}

pub fn format_link_end(row: &AskedPost) -> String {
    if row.post.list_hand_places().is_empty() {
        let maker = row.maker.as_deref().unwrap_or(MAKER);
        return format!("It goes out {}. We tell {maker}", format_moment(&row.post));
    }
    format_yes_end(row)
}

pub fn format_yes_end(row: &AskedPost) -> String {
    let (post, day) = (&row.post, format_moment(&row.post));
    let planner = row.planner.as_deref().unwrap_or("The person who made it");
    if post.list_hand_places().is_empty() {
        return format!("Your last post goes out {day}");
    }
    match (row.is_yours, post.can_remind) {
        (true, true) => format!("You get a reminder {day}"),
        (true, false) => format!("You post it {day}"),
        (false, true) => format!("{planner} gets a reminder {day}"),
        (false, false) => format!("{planner} posts it {day}"),
    }
}

pub fn format_asked_title(count: usize) -> String {
    match count {
        1 => "1 post waits for your yes".to_string(),
        count => format!("{count} posts wait for your yes"),
    }
}

pub fn format_again(count: usize) -> String {
    match count {
        1 => "Read the post that waits".to_string(),
        count => format!("Read the {count} posts that wait"),
    }
}

pub fn format_left_posts(count: usize) -> String {
    match count {
        0 => "You can close this page".to_string(),
        1 => "1 more post waits for your yes".to_string(),
        count => format!("{count} more posts wait for your yes"),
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
