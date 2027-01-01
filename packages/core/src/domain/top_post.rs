use std::cmp::Reverse;
use std::collections::HashSet;

use chrono::{DateTime, Duration, Utc};
use serde::Serialize;

use super::post::Post;
use super::post_place::PostPlace;
use super::post_result::{PostResult, ResultKind};
use super::post_usual::{list_period, MIN_POSTS};

const TOP_DAYS: i64 = 90;
const MOST_TOP: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
pub struct TopResult {
    pub place: PostPlace,
    pub views: i64,
}

pub fn list_top_posts(results: &[PostResult], now: DateTime<Utc>) -> Vec<(&Post, TopResult)> {
    let rows = list_period(results, (now - Duration::days(TOP_DAYS), now));
    let rows = rows.into_iter().filter_map(|row| {
        let views = row.find_count(ResultKind::Views)?;
        let place = row.posted.place;
        Some((&row.post, TopResult { place, views }))
    });
    let mut rows: Vec<_> = rows.collect();
    rows.sort_by_key(|(_, top)| Reverse(top.views));
    let mut seen = HashSet::new();
    rows.retain(|(post, _)| seen.insert(post.id));
    if rows.len() < MIN_POSTS {
        return Vec::new();
    }
    rows.retain(|(_, top)| top.views > 0);
    rows.truncate(MOST_TOP);
    rows
}

#[cfg(test)]
#[path = "top_post_tests.rs"]
mod tests;
