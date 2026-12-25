use crate::api::late_calls::LatePost;
use crate::api::plan_types::PlanTime;
use crate::api::post_types::Post;
use crate::clock::format_clock;
use crate::views::publish::plan_words::join_places;

pub const LATE_DETAIL: &str = "Their days are over. kilat finds new days for all of them";

pub fn split_late(posts: Vec<Post>) -> (Vec<Post>, Vec<Post>) {
    let (late, others): (Vec<Post>, Vec<Post>) =
        posts.iter().cloned().partition(|post| post.send.is_late);
    if late.len() < 2 {
        return (Vec::new(), posts);
    }
    (late, others)
}

pub fn format_late_title(count: usize) -> String {
    match count {
        0 => "No post is late".to_string(),
        1 => "1 post still waits".to_string(),
        count => format!("{count} posts still wait"),
    }
}

pub fn format_plan_again(count: usize) -> String {
    match count {
        1 => "Plan it again".to_string(),
        2 => "Plan both again".to_string(),
        count => format!("Plan all {count} again"),
    }
}

pub fn format_old_days(posts: &[Post]) -> String {
    let days = posts.iter().filter_map(|post| post.plan_time.as_ref());
    let mut days = days.map(|time| time.day.as_str());
    let Some(first) = days.next() else {
        return String::new();
    };
    match days.next_back().filter(|last| *last != first) {
        Some(last) => format!("Planned for {first} to {last}"),
        None => format!("Planned for {first}"),
    }
}

pub fn find_new_time(rows: &[LatePost], id: &str) -> Option<PlanTime> {
    let row = rows.iter().find(|row| row.post.id == id);
    row.map(|row| row.time.clone())
}

pub fn format_new_title(count: usize) -> (String, &'static str) {
    if count == 1 {
        return ("A new day for your post".to_string(), "At your usual time");
    }
    let title = format!("New days for {count} posts");
    (title, "One post a day, at your usual time")
}

pub fn format_new_time(time: &PlanTime) -> String {
    let mut letters = time.day.chars();
    let first: String = letters
        .next()
        .into_iter()
        .flat_map(char::to_uppercase)
        .collect();
    format!("{first}{}, {}", letters.as_str(), format_clock(&time.time))
}

pub fn format_old_plan(row: &LatePost) -> String {
    let places = join_places(&row.post.list_hand_places());
    let day = row.post.plan_time.as_ref().map(|time| time.day.as_str());
    day.map_or_else(|| places.clone(), |day| format!("{places}, was {day}"))
}

pub fn format_use_days(count: usize) -> &'static str {
    if count == 1 {
        "Use this day"
    } else {
        "Use these days"
    }
}

pub fn format_saved_days(count: usize) -> String {
    match count {
        1 => "Your post has a new day".to_string(),
        count => format!("Your {count} posts have new days"),
    }
}

#[cfg(test)]
#[path = "late_words_tests.rs"]
mod tests;
