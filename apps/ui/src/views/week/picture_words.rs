use crate::views::week::idea_words::format_ideas;

pub const START_LINE: &str =
    "One is enough to start. Use a photo of your work, your team or your screen";
pub const WEEKLY_LINE: &str = "Add a picture, and kilat makes your posts";

pub fn format_picture_title(count: usize) -> String {
    let verb = if count == 1 { "waits" } else { "wait" };
    format!("{} {verb} for a picture", format_ideas(count))
}

#[cfg(test)]
#[path = "picture_words_tests.rs"]
mod tests;
