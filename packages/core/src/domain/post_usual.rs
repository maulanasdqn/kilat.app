use chrono::{DateTime, Duration, Utc};
use serde::Serialize;

use super::post_result::{PostResult, ResultKind, ResultNumbers};

pub const MIN_POSTS: usize = 5;
const RATE_VIEWS: i64 = 100;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, utoipa::ToSchema)]
pub struct UsualNumbers {
    pub views: Option<i64>,
    pub likes: Option<i64>,
    pub comments: Option<i64>,
    pub shares: Option<i64>,
    pub rate: Option<i64>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, utoipa::ToSchema)]
pub struct ResultSum {
    pub count: Option<i64>,
    pub post_count: usize,
    pub change: Option<i64>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, utoipa::ToSchema)]
pub struct ResultSums {
    pub views: ResultSum,
    pub likes: ResultSum,
    pub comments: ResultSum,
    pub shares: ResultSum,
}

impl ResultNumbers {
    pub fn find_rate(&self) -> Option<i64> {
        let known = [self.likes, self.comments, self.shares];
        let mut known = known.into_iter().flatten().peekable();
        known.peek()?;
        let sum: i64 = known.sum();
        let is_possible = self.views > 0 && sum <= self.views;
        is_possible.then(|| (sum * RATE_VIEWS * 2 + self.views) / (self.views * 2))
    }
}

pub(super) fn find_middle(mut counts: Vec<i64>) -> Option<i64> {
    counts.sort_unstable();
    let half = counts.len() / 2;
    let upper = *counts.get(half)?;
    if counts.len() % 2 == 1 {
        return Some(upper);
    }
    Some(i64::midpoint(counts[half - 1], upper))
}

fn find_usual_count(
    others: &[&PostResult],
    find_count: impl Fn(&PostResult) -> Option<i64>,
) -> Option<i64> {
    let counts: Vec<i64> = others.iter().filter_map(|row| find_count(row)).collect();
    if counts.len() + 1 < MIN_POSTS {
        return None;
    }
    find_middle(counts)
}

pub fn find_usual(results: &[PostResult], row: &PostResult) -> UsualNumbers {
    let turn = row.posted.build_turn();
    let is_other = |other: &&PostResult| {
        let is_same = other.post.id == row.post.id && other.posted.build_turn() == turn;
        other.posted.place == row.posted.place && !is_same
    };
    let others: Vec<&PostResult> = results.iter().filter(is_other).collect();
    let find_kind = |kind| find_usual_count(&others, |other| other.find_count(kind));
    UsualNumbers {
        views: find_kind(ResultKind::Views),
        likes: find_kind(ResultKind::Likes),
        comments: find_kind(ResultKind::Comments),
        shares: find_kind(ResultKind::Shares),
        rate: find_usual_count(&others, |other| other.saved.as_ref()?.numbers.find_rate()),
    }
}

fn count_kind(rows: &[&PostResult], kind: ResultKind) -> (Option<i64>, usize) {
    let counts: Vec<i64> = rows.iter().filter_map(|row| row.find_count(kind)).collect();
    let sum = (!counts.is_empty()).then(|| counts.iter().sum());
    (sum, counts.len())
}

pub fn list_period(
    results: &[PostResult],
    (since, until): (DateTime<Utc>, DateTime<Utc>),
) -> Vec<&PostResult> {
    let is_inside = |row: &&PostResult| {
        let posted_at = row.posted.posted_at;
        posted_at > since && posted_at <= until
    };
    results.iter().filter(is_inside).collect()
}

pub fn build_sums(results: &[PostResult], (days, now): (i64, DateTime<Utc>)) -> ResultSums {
    let start = now - Duration::days(days);
    let current = list_period(results, (start, now));
    let before = list_period(results, (start - Duration::days(days), start));
    let build_sum = |kind| {
        let (count, post_count) = count_kind(&current, kind);
        let (old, _) = count_kind(&before, kind);
        ResultSum {
            count,
            post_count,
            change: count.zip(old).map(|(count, old)| count - old),
        }
    };
    ResultSums {
        views: build_sum(ResultKind::Views),
        likes: build_sum(ResultKind::Likes),
        comments: build_sum(ResultKind::Comments),
        shares: build_sum(ResultKind::Shares),
    }
}

#[cfg(test)]
#[path = "post_usual_tests.rs"]
mod tests;
