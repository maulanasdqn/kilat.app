use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::post_result::PostResult;
use super::post_usual::MIN_POSTS;

const ASK_DAYS: i64 = 7;
const QUIET_DAYS: i64 = 7;
const QUIET_STOPS: usize = 2;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionStop {
    pub post_id: Uuid,
    pub turn: String,
    pub stopped_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResultWay<'all> {
    pub known: usize,
    pub wanted: usize,
    pub next: &'all PostResult,
}

fn is_quiet(results: &[PostResult], stops: &[QuestionStop], now: DateTime<Utc>) -> bool {
    let saves = results.iter().filter_map(|row| row.saved.as_ref());
    let last_save = saves.map(|saved| saved.saved_at).max();
    let times = stops.iter().map(|stop| stop.stopped_at);
    let later = times.filter(|time| last_save.is_none_or(|saved_at| *time > saved_at));
    let later: Vec<DateTime<Utc>> = later.collect();
    let is_new = |time: &DateTime<Utc>| now - *time < Duration::days(QUIET_DAYS);
    later.len() >= QUIET_STOPS && later.iter().any(is_new)
}

pub fn find_asked_result<'all>(
    results: &'all [PostResult],
    stops: &[QuestionStop],
    now: DateTime<Utc>,
) -> Option<&'all PostResult> {
    if is_quiet(results, stops, now) {
        return None;
    }
    let is_stopped = |row: &PostResult| {
        let turn = row.posted.build_turn();
        let mut stops = stops.iter();
        stops.any(|stop| stop.post_id == row.post.id && stop.turn == turn)
    };
    let is_new = |row: &PostResult| now - row.posted.posted_at < Duration::days(ASK_DAYS);
    let mut rows = results.iter();
    rows.find(|row| row.can_add_numbers(now) && is_new(row) && !is_stopped(row))
}

pub fn find_result_way<'all>(
    results: &'all [PostResult],
    saved: &PostResult,
    now: DateTime<Utc>,
) -> Option<ResultWay<'all>> {
    let place = saved.posted.place;
    let is_known = |row: &&PostResult| row.posted.place == place && row.saved.is_some();
    let open = results.iter().filter(|row| row.can_add_numbers(now));
    let next = open.max_by_key(|row| (row.posted.place == place, row.posted.posted_at))?;
    Some(ResultWay {
        known: results.iter().filter(is_known).count(),
        wanted: MIN_POSTS,
        next,
    })
}

#[cfg(test)]
#[path = "result_question_tests.rs"]
mod tests;
