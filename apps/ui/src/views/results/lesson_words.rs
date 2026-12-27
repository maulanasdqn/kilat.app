use crate::api::result_types::PostLesson;
use crate::api::result_types::PostOpening;
use crate::views::format::format_count;
use crate::views::results::result_words::UsualLevel;

const SAME_VIEWS: i64 = 100;
const MANY_POSTS: i64 = 5;
pub const MORE_CAROUSELS: &str = "Make another carousel";

fn format_gain(percent: i64) -> String {
    let times = |count| format!("{} times the views", format_count(count));
    match UsualLevel::compare(percent, SAME_VIEWS) {
        UsualLevel::Times(2) => "twice the views".to_string(),
        UsualLevel::Over(2) => "more than twice the views".to_string(),
        UsualLevel::Times(count) => times(count),
        UsualLevel::Over(count) => format!("more than {}", times(count)),
        _ => "more views".to_string(),
    }
}

fn format_group(lesson: &PostLesson) -> String {
    let is_one = lesson.count == 1;
    let start = if is_one { "starts" } else { "start" };
    let have = if is_one { "has" } else { "have" };
    let method = match lesson.opening {
        _ if lesson.is_carousel && is_one => "is a carousel".to_string(),
        _ if lesson.is_carousel => "are carousels".to_string(),
        PostOpening::Question => format!("{start} with a question"),
        PostOpening::Number => format!("{have} a number in the first line"),
        PostOpening::Plain => format!("{start} with no question and no number"),
    };
    let count = format_count(lesson.count);
    format!("In 90 days, {count} of {} posts {method}", lesson.total)
}

pub fn format_lesson_title(lesson: &PostLesson) -> &'static str {
    match lesson.opening {
        _ if lesson.percent.is_none() => "No clear winner yet",
        _ if lesson.is_carousel => "Carousels work best for you",
        PostOpening::Question => "Questions work best for you",
        PostOpening::Number => "Numbers work best for you",
        PostOpening::Plain => "A simple first line works best for you",
    }
}

pub fn format_lesson_line(lesson: &PostLesson) -> String {
    let group = format_group(lesson);
    match (lesson.percent, lesson.count) {
        (Some(percent), _) => format!("{group}. They get {}", format_gain(percent)),
        (None, 0) => format!("{group}. Try one"),
        (None, count) if count < MANY_POSTS => format!("{group}. Try one more"),
        (None, _) => "No way to start gets clearly more views than the others".to_string(),
    }
}

pub fn format_lesson_action(lesson: &PostLesson) -> &'static str {
    match lesson.opening {
        _ if lesson.example_id.is_none() => "Write a post",
        _ if lesson.is_carousel => MORE_CAROUSELS,
        PostOpening::Question => "Write another question",
        PostOpening::Number => "Write another one with a number",
        PostOpening::Plain => "Write another one",
    }
}

#[cfg(test)]
#[path = "lesson_words_tests.rs"]
mod tests;
