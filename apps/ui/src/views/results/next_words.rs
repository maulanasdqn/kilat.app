use crate::api::result_types::NextPost;
use crate::clock::format_clock;
use crate::views::publish::format_on_day;
use crate::views::publish::join_places;

pub fn format_next_title(next: &NextPost) -> String {
    if next.is_due {
        return "Your first post waits for you".to_string();
    }
    let day = format_on_day(&next.time.day);
    format!("Your first post goes out {day}")
}

pub fn format_next_detail(next: &NextPost) -> String {
    let places = join_places(&next.places);
    let clock = format_clock(&next.time.time);
    format!("“{}” on {places}, at {clock}", next.title)
}

#[cfg(test)]
#[path = "next_words_tests.rs"]
mod tests;
