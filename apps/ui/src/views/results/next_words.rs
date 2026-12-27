use crate::api::plan_types::PostPlace;
use crate::api::result_types::NextPost;
use crate::api::result_types::NextResult;
use crate::api::result_types::SavedWay;
use crate::clock::format_clock;
use crate::views::publish::format_on_day;
use crate::views::publish::join_places;

pub fn format_way_title(way: &SavedWay) -> String {
    let missing = way.wanted - way.known;
    let noun = if missing == 1 { "post" } else { "posts" };
    format!("{missing} more {noun}, then kilat compares")
}

pub fn format_way_line(way: &SavedWay, place: PostPlace) -> String {
    let (wanted, name) = (way.wanted, place.get_name());
    format!("With {wanted} posts on {name}, you see which ones do better than usual")
}

pub fn format_way_next(next: &NextResult) -> String {
    format!("Next, {}, {}", next.place.get_name(), next.day)
}

pub fn format_next_title(next: &NextPost) -> String {
    if next.is_due {
        return "Your first post waits for you".to_string();
    }
    let day = format_on_day(&next.time.day);
    format!("Your first post goes out {day}")
}

pub fn format_first_help(next: &NextPost) -> &'static str {
    if next.is_article {
        "One day after it goes out, you add its views and comments here"
    } else {
        "One day after it goes out, you see its views, likes, comments and shares here"
    }
}

pub fn format_next_detail(next: &NextPost) -> String {
    let places = join_places(&next.places);
    let clock = format_clock(&next.time.time);
    format!("“{}” on {places}, at {clock}", next.title)
}

#[cfg(test)]
#[path = "next_words_tests.rs"]
mod tests;
