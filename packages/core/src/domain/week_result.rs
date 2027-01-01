use chrono::{DateTime, Duration, Utc};
use uuid::Uuid;

use super::post_lesson::{find_lesson, PostLesson};
use super::post_place::PostPlace;
use super::post_result::{PostResult, ResultKind, ResultNumbers};
use super::post_usual::find_usual;
use super::week_idea::WeekIdea;

const NEW_DAYS: i64 = 7;
const SAME_VIEWS: i64 = 100;
const WEEK_PAGE: &str = "/publish/week";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeekResult {
    pub key: String,
    pub name: String,
    pub place: PostPlace,
    pub image_key: Option<String>,
    pub numbers: ResultNumbers,
    pub percent: Option<i64>,
    pub lesson: Option<PostLesson>,
}

fn find_percent(results: &[PostResult], row: &PostResult) -> Option<i64> {
    let views = row.find_count(ResultKind::Views)?;
    let usual = find_usual(results, row).views.filter(|usual| *usual > 0)?;
    Some(views * SAME_VIEWS / usual)
}

fn build_key(row: &PostResult) -> String {
    format!("result:{}:{}", row.post.id, row.posted.build_turn())
}

pub fn find_week_result(
    results: &[PostResult],
    (now, sent): (DateTime<Utc>, &[String]),
) -> Option<WeekResult> {
    let is_new = |row: &&PostResult| {
        let saved_at = row.saved.as_ref().map(|saved| saved.saved_at);
        let is_fresh = saved_at.is_some_and(|time| now - time <= Duration::days(NEW_DAYS));
        is_fresh && !sent.contains(&build_key(row))
    };
    let new = results.iter().filter(is_new);
    let seen = new.filter(|row| row.find_count(ResultKind::Views) > Some(0));
    let scored = seen.map(|row| (find_percent(results, row), row));
    let (percent, best) = scored.max_by_key(|(percent, row)| {
        let level = percent.unwrap_or(SAME_VIEWS);
        (level, row.find_count(ResultKind::Views))
    })?;
    Some(WeekResult {
        key: build_key(best),
        name: best.post.format_name(),
        place: best.posted.place,
        image_key: best.post.product.image_key.clone(),
        numbers: best.saved.as_ref()?.numbers,
        percent,
        lesson: find_lesson(results, now).filter(|lesson| lesson.percent.is_some()),
    })
}

impl WeekIdea {
    pub fn build_page_path(&self) -> String {
        let build = |kind: &str, id: Uuid| format!("/create/{kind}/{id}");
        let like = self.like_id.map(|id| build("like", id));
        let question = self.question_id.map(|id| build("question", id));
        let ad = self.ad_id.map(|id| build("ad", id));
        let page = like.or(question).or(ad);
        page.unwrap_or_else(|| WEEK_PAGE.to_string())
    }
}

#[cfg(test)]
#[path = "week_result_tests.rs"]
mod tests;
