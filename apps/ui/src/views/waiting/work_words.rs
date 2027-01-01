use crate::api::card_work::NewsKind;
use crate::api::card_work::WorkCard;
use crate::api::card_work::WorkNews;
use crate::api::project_types::ProjectTemplate;
use crate::route::Route;
use crate::views::dates::format_days_ago;
use crate::views::projects::BoardFilter;

const HOUR: i64 = 60;
const DAY: i64 = 24 * HOUR;

fn format_count(count: i64, name: &str) -> String {
    let end = if count == 1 { "" } else { "s" };
    format!("{count} {name}{end}")
}

pub fn build_card_route(project_id: &str, number: i64) -> Route {
    Route::Project {
        id: project_id.to_string(),
        filter: BoardFilter {
            card: Some(number),
            ..BoardFilter::default()
        },
    }
}

pub fn get_due_title(cards: &[WorkCard]) -> &'static str {
    let is_sales = |card: &WorkCard| card.template == ProjectTemplate::Sales;
    if cards.iter().all(is_sales) {
        return "Follow up today";
    }
    "Due today"
}

pub fn format_late(days: i64) -> Option<String> {
    (days > 0).then(|| format!("{} late", format_count(days, "day")))
}

pub fn format_minutes_ago(minutes: i64) -> Option<String> {
    match minutes {
        ..1 => Some("just now".to_string()),
        minutes @ 1..HOUR => Some(format!("{} ago", format_count(minutes, "minute"))),
        minutes @ HOUR..DAY => Some(format!("{} ago", format_count(minutes / HOUR, "hour"))),
        _ => None,
    }
}

fn format_time(news: &WorkNews) -> Option<String> {
    let time = format_minutes_ago(news.minutes_ago);
    time.or_else(|| format_days_ago(&news.created_at))
}

pub fn format_news_title(news: &WorkNews) -> String {
    match news.kind {
        NewsKind::Given => format!("{} is yours now", news.title),
        NewsKind::Note => format!("A note on {}", news.title),
    }
}

pub fn format_news_line(news: &WorkNews) -> String {
    let from = news.from.as_deref().unwrap_or("Your team");
    match format_time(news) {
        Some(time) => format!("{from}, {time}"),
        None => from.to_string(),
    }
}

#[cfg(test)]
#[path = "work_words_tests.rs"]
mod tests;
