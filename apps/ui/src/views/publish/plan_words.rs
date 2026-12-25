use crate::api::plan_types::PlanTime;
use crate::api::plan_types::PostPlace;
use crate::api::plan_types::PostWeek;
use crate::api::post_types::Post;
use crate::api::post_types::PostState;
use crate::clock::format_clock;
use crate::route::Route;
use crate::views::dates::format_date;
use crate::views::format::format_noun_count;

pub const CHECK_VIDEO: &str = "Check your video";

pub fn join_places(places: &[PostPlace]) -> String {
    let names: Vec<&str> = places.iter().map(|place| place.get_name()).collect();
    match names.split_last() {
        Some((last, first)) if !first.is_empty() => format!("{} and {last}", first.join(", ")),
        _ => names.concat(),
    }
}

pub fn format_long_words(place: PostPlace, post: &Post) -> Option<String> {
    let max = place.find_max_letters()?;
    let count = post.count_letters(place);
    let name = place.get_name();
    (count > max).then(|| format!("{name} takes {max} letters. Your post has {count}"))
}

pub fn format_other_words(post: &Post, place: PostPlace) -> Option<String> {
    post.find_place_words(place)?;
    let places = post.plan.iter().flat_map(|plan| plan.places.clone());
    let others: Vec<PostPlace> = places.filter(|other| *other != place).collect();
    let verb = if others.len() == 1 { "gets" } else { "get" };
    let name = place.get_name();
    if others.is_empty() {
        return Some(format!("Only {name} gets these words"));
    }
    Some(format!(
        "Only {name} gets these words. {} {verb} the long text",
        join_places(&others)
    ))
}

pub fn can_shorten(post: &Post, place: PostPlace) -> bool {
    post.moved.is_none() && post.changes_left > 0 && format_long_words(place, post).is_some()
}

pub fn format_continue(places: &[PostPlace]) -> String {
    match places {
        [] => "Choose where to post".to_string(),
        [place] => format!("Continue with {}", place.get_name()),
        places => format!("Continue with {} places", places.len()),
    }
}

fn is_named_day(day: &str) -> bool {
    ["today", "tomorrow", "yesterday"].contains(&day)
}

pub fn format_on_day(day: &str) -> String {
    if is_named_day(day) {
        return day.to_string();
    }
    format!("on {day}")
}

pub fn format_moment(time: &PlanTime) -> String {
    let mut letters = time.day.chars();
    let first: String = letters
        .next()
        .into_iter()
        .flat_map(char::to_uppercase)
        .collect();
    format!(
        "{first}{} at {}",
        letters.as_str(),
        format_clock(&time.time)
    )
}

pub fn format_plan_line(post: &Post) -> Option<String> {
    let (plan, time) = (post.plan.as_ref()?, post.plan_time.as_ref()?);
    if post.send.problem.is_some() {
        return Some("It did not go out to WordPress".to_string());
    }
    if post.is_due {
        let places = join_places(&plan.list_hand_places());
        return Some(format!("Time to post on {places}"));
    }
    let places = join_places(&plan.places);
    Some(format!("{}, {places}", format_moment(time)))
}

pub fn format_next_post(post: &Post) -> Option<String> {
    let time = post.plan_time.as_ref()?;
    let moment = format!(
        "{} at {}",
        format_on_day(&time.day),
        format_clock(&time.time)
    );
    let ending = if post.is_fully_auto() {
        "It goes out by itself"
    } else if post.can_remind {
        "We email you a link then, with the words and the photo ready"
    } else {
        "Open kilat then. The words and the photo are ready"
    };
    Some(format!("Your next post is {moment}. {ending}"))
}

pub fn format_reminder(post: &Post) -> String {
    let time = post.plan_time.as_ref().map(|time| format_clock(&time.time));
    let time = time.unwrap_or_default();
    let hand_places = join_places(&post.list_hand_places());
    if post.is_fully_auto() {
        return format!("At {time} kilat posts it to WordPress. You do nothing");
    }
    if post.has_auto_place() {
        return format!(
            "At {time} kilat posts it to WordPress. The post for {hand_places} is at the top of Home then"
        );
    }
    if post.can_remind {
        return format!("At {time} we email you a link. It opens your post, ready to send");
    }
    format!(
        "At {time} the post is at the top of Home. Add it to your calendar, and your phone reminds you"
    )
}

pub fn format_day_name(date: &str, (today, weekday): (&str, &str)) -> String {
    if date == today {
        return "Today".to_string();
    }
    let day = date.rsplit('-').next().unwrap_or_default();
    format!("{weekday} {}", day.trim_start_matches('0'))
}

pub fn format_week_title(week: &PostWeek, place: i32) -> String {
    let planned: usize = week.days.iter().map(|day| day.planned.len()).sum();
    let posted: usize = week.days.iter().map(|day| day.posted.len()).sum();
    let build_count = |count: usize| i64::try_from(count).unwrap_or(i64::MAX);
    if place < 0 {
        return match posted {
            0 => "Nothing went out".to_string(),
            count => format!("{} went out", format_noun_count(build_count(count), "post")),
        };
    }
    let due = if place == 0 { week.due.len() } else { 0 };
    let span = if place == 0 { " this week" } else { "" };
    match planned + due {
        1 if due == 1 => "1 post waits for you".to_string(),
        count if count == due && due > 0 => format!("{due} posts wait for you"),
        0 => format!("Nothing planned{span}"),
        count => format!("{}{span}", format_noun_count(build_count(count), "post")),
    }
}

pub fn format_week_span(week: &PostWeek) -> Option<String> {
    let (first, last) = (week.days.first()?, week.days.last()?);
    Some(format!(
        "{} to {}",
        format_date(&first.date)?,
        format_date(&last.date)?
    ))
}

pub fn find_plan_problem(post: &Post) -> Option<String> {
    if post.state == PostState::Writing {
        return Some("See the new words".to_string());
    }
    match post.claims.len() {
        0 if post.has_video_claim() => Some(CHECK_VIDEO.to_string()),
        0 => post.send.problem.map(|_| "See what to do".to_string()),
        1 => Some("Check one sentence".to_string()),
        count => Some(format!("Check {count} sentences")),
    }
}

pub fn find_problem_page(post: &Post) -> Route {
    let id = post.id.clone();
    if post.has_video_claim() {
        return Route::VideoPage { id };
    }
    if post.claims.is_empty() && post.send.problem.is_some() {
        return Route::PhonePost { id };
    }
    Route::PostPage { id }
}

pub fn format_problem_title(post: &Post) -> String {
    if !post.has_open_claim() && post.send.problem.is_some() {
        return "It did not go out to WordPress".to_string();
    }
    let time = post.plan_time.as_ref();
    match time.filter(|_| !post.is_due) {
        Some(time) => format!("This post cannot go out {} yet", format_on_day(&time.day)),
        None => "This post cannot go out yet".to_string(),
    }
}

#[cfg(test)]
#[path = "plan_words_tests.rs"]
mod tests;
