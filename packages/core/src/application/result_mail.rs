use uuid::Uuid;

use super::post_mail::Letter;
use super::week_mail::{build_change_line, format_week_end, WEEK_END};
use crate::domain::mail_page::{MailOffer, MailPage, MailPart};
use crate::domain::mail_port::Mail;
use crate::domain::media::{build_picture_link, PictureSize};
use crate::domain::post_lesson::{PostLesson, PostOpening};
use crate::domain::post_result::ResultNumbers;
use crate::domain::week_change::WeekChange;
use crate::domain::week_result::WeekResult;

const SAME_VIEWS: i64 = 100;
const MORE_VIEWS: i64 = 120;
const TWICE_VIEWS: i64 = 180;
const DIGITS: usize = 3;
const RESULT_END: &str = "You get this email on Monday, and only when you have a result";
const NEXT_LABEL: &str = "Your next post";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NextWork {
    pub title: String,
    pub path: String,
}

fn format_count(count: i64) -> String {
    let digits = count.to_string();
    let parts = digits.as_bytes().rchunks(DIGITS).rev();
    let parts = parts.map(|part| String::from_utf8_lossy(part).into_owned());
    parts.collect::<Vec<_>>().join(",")
}

fn format_noun(count: i64, name: &str) -> String {
    let end = if count == 1 { "" } else { "s" };
    format!("{} {name}{end}", format_count(count))
}

fn format_times(percent: i64) -> Option<String> {
    if percent < TWICE_VIEWS {
        return None;
    }
    let times = (percent + SAME_VIEWS / 2) / SAME_VIEWS;
    let middle = times * SAME_VIEWS;
    let is_near = (percent - middle).abs() * 10 <= middle;
    let (start, times) = if is_near {
        ("", times)
    } else {
        ("more than ", percent / SAME_VIEWS)
    };
    Some(match times {
        2 => format!("{start}twice"),
        times => format!("{start}{} times", format_count(times)),
    })
}

fn format_subject(result: &WeekResult) -> String {
    let name = &result.name;
    let percent = result.percent.unwrap_or_default();
    match format_times(percent) {
        Some(times) => format!("{name} got {times} your usual views"),
        None if percent >= MORE_VIEWS => format!("{name} got more views than usual"),
        None => format!("{name} got {}", format_noun(result.numbers.views, "view")),
    }
}

fn format_title(numbers: &ResultNumbers) -> String {
    let views = format_noun(numbers.views, "view");
    let kinds = [
        (numbers.comments, "comment"),
        (numbers.shares, "share"),
        (numbers.likes, "like"),
    ];
    let mut kinds = kinds.into_iter();
    let second = kinds.find_map(|(count, name)| Some((count.filter(|count| *count > 0)?, name)));
    match second {
        Some((count, name)) => format!("{views}, and {}", format_noun(count, name)),
        None => views,
    }
}

fn format_lesson(lesson: &PostLesson) -> Option<String> {
    let percent = lesson.percent?;
    let method = match lesson.opening {
        _ if lesson.is_carousel => "are carousels",
        PostOpening::Question => "start with a question",
        PostOpening::Number => "have a number in the first line",
        PostOpening::Plain => "start with no question and no number",
    };
    let times = format_times(percent);
    let gain = times.map_or_else(
        || "more views than the others".to_string(),
        |times| format!("{times} the views of the others"),
    );
    let (count, total) = (lesson.count, lesson.total);
    Some(format!(
        "In 90 days, {count} of your {total} posts {method}. They get {gain}"
    ))
}

fn format_detail(result: &WeekResult) -> String {
    let start = format!("{} went out on {}", result.name, result.place.get_name());
    match result.lesson.as_ref().and_then(format_lesson) {
        Some(lesson) => format!("{start}. {lesson}"),
        None => start,
    }
}

impl Letter {
    pub fn build_result_mail(
        &self,
        (workspace_id, result): (Uuid, &WeekResult),
        next: Option<&NextWork>,
        (changes, needs): (&[WeekChange], Vec<MailPart>),
    ) -> Mail {
        let key = result.image_key.as_deref();
        let picture = build_picture_link(&self.site_url, key, PictureSize::Wide);
        let next = next.map(|next| MailOffer {
            title: next.title.clone(),
            text: NEXT_LABEL.to_string(),
            action: self.build_brand_link(workspace_id, ("Make this post", &next.path)),
        });
        let others = changes.iter();
        let others = others.map(|change| build_change_line(self, workspace_id, change));
        let end = if changes.is_empty() {
            RESULT_END
        } else {
            WEEK_END
        };
        let end = format_week_end(end, &needs);
        let page = MailPage::default()
            .add_parts(picture.map(MailPart::Picture))
            .add_part(MailPart::Title(format_title(&result.numbers)))
            .add_part(MailPart::Text(format_detail(result)))
            .add_parts(next.map(MailPart::Next))
            .add_parts(needs)
            .add_parts(others)
            .add_part(MailPart::End(end));
        self.build_mail(&format_subject(result), page)
    }
}

#[cfg(test)]
#[path = "result_mail_tests.rs"]
mod tests;
