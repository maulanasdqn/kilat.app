use std::cmp::Reverse;
use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::Json;
use chrono::{DateTime, Duration, Utc};
use chrono_tz::Tz;
use kilat_core::domain::carousel::Card;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post_lesson::{find_lesson, PostLesson};
use kilat_core::domain::post_place::PostPlace;
use kilat_core::domain::post_plan::{build_local_time, LocalTime};
use kilat_core::domain::post_result::{list_results, PostResult, ResultKind, ResultNumbers};
use kilat_core::domain::post_usual::{
    build_sums, find_usual, list_period, ResultSums, UsualNumbers,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::next_post::{find_next_post, NextPost};
use super::post_plans::load_shown_zone;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const PERIODS: [i64; 3] = [7, 30, 90];
const FIRST_PERIOD: i64 = 30;
const MOST_ROWS: usize = 1_000;
const MISSING_RESULT: &str = "This post did not go out there.";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ResultSort {
    #[default]
    Newest,
    Views,
}

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct ResultQuery {
    pub days: Option<i64>,
    #[serde(default)]
    pub sort: ResultSort,
    pub max: usize,
    pub time_zone: Option<String>,
}

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct ZoneQuery {
    pub time_zone: Option<String>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct ResultRow {
    pub post_id: Uuid,
    pub turn: String,
    pub title: String,
    pub image_key: Option<String>,
    pub image_url: Option<String>,
    pub place: PostPlace,
    pub link: Option<String>,
    pub is_article: bool,
    pub is_carousel: bool,
    pub card: Option<Card>,
    pub day: String,
    pub is_today: bool,
    pub numbers: Option<ResultNumbers>,
    pub rate: Option<i64>,
    pub usual: UsualNumbers,
    pub saved_time: Option<LocalTime>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct ResultPage {
    pub days: i64,
    pub has_posts: bool,
    pub count: usize,
    pub has_more: bool,
    pub sums: ResultSums,
    pub lesson: Option<PostLesson>,
    pub rows: Vec<ResultRow>,
    pub next: Option<NextPost>,
}

pub async fn load_results(state: &AppState, owner: Uuid) -> Result<Vec<PostResult>, DomainError> {
    let posts = &state.marketing.posts.find_service()?.posts;
    let (rows, numbers) = tokio::try_join!(posts.list_posted(owner), posts.list_numbers(owner))?;
    Ok(list_results(rows, &numbers))
}

pub fn build_row(all: &[PostResult], row: &PostResult, clock: (Tz, DateTime<Utc>)) -> ResultRow {
    let (post, posted) = (&row.post, &row.posted);
    let time = build_local_time(posted.posted_at, clock);
    let saved = row.saved.as_ref();
    ResultRow {
        post_id: post.id,
        turn: posted.build_turn(),
        title: post.format_short_title(),
        image_key: post.product.image_key.clone(),
        image_url: post.product.image_url.clone(),
        place: posted.place,
        link: posted.link.clone(),
        is_article: post.article.is_some(),
        is_carousel: post.is_carousel(),
        card: post.list_cards().first().cloned(),
        is_today: time.date == build_local_time(clock.1, clock).date,
        day: time.day,
        numbers: saved.map(|saved| saved.numbers),
        rate: saved.and_then(|saved| saved.numbers.find_rate()),
        usual: find_usual(all, row),
        saved_time: saved.map(|saved| build_local_time(saved.saved_at, clock)),
    }
}

pub fn find_result<'all>(
    all: &'all [PostResult],
    (id, turn): (Uuid, &str),
) -> Result<&'all PostResult, DomainError> {
    let mut rows = all.iter();
    let found = rows.find(|row| row.post.id == id && row.posted.build_turn() == turn);
    found.ok_or_else(|| DomainError::NotFound(MISSING_RESULT.to_string()))
}

#[utoipa::path(get, path = "/api/v1/results", tag = "Results", security(("api_key" = [])),
    params(ResultQuery),
    responses((status = 200, body = ResultPage, description = "Each post that went out in the period, with its numbers. A post that went out in two places has two rows")))]
pub async fn list_post_results(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Query(query): Query<ResultQuery>,
) -> ApiResult<Json<ResultPage>> {
    let days = query.days.filter(|days| PERIODS.contains(days));
    let days = days.unwrap_or(FIRST_PERIOD);
    let zone = load_shown_zone(&state, &member, query.time_zone).await?;
    let all = load_results(&state, member.workspace_id).await?;
    let now = Utc::now();
    let mut rows = list_period(&all, (now - Duration::days(days), now));
    if query.sort == ResultSort::Views {
        rows.sort_by_key(|row| Reverse(row.find_count(ResultKind::Views)));
    }
    let next = if all.is_empty() {
        find_next_post(&state, member.workspace_id, (zone, now)).await?
    } else {
        None
    };
    let max = query.max.min(MOST_ROWS);
    let shown = rows.iter().take(max);
    Ok(Json(ResultPage {
        next,
        days,
        has_posts: !all.is_empty(),
        count: rows.len(),
        has_more: rows.len() > max && max < MOST_ROWS,
        sums: build_sums(&all, (days, now)),
        lesson: find_lesson(&all, now),
        rows: shown.map(|row| build_row(&all, row, (zone, now))).collect(),
    }))
}

#[utoipa::path(get, path = "/api/v1/results/{id}/{turn}", tag = "Results", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID"),
           ("turn" = String, Path, description = "The place and the time of the post"), ZoneQuery),
    responses((status = 200, body = ResultRow), (status = 404, description = "Not found")))]
pub async fn read_result(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path((id, turn)): Path<(Uuid, String)>,
    Query(query): Query<ZoneQuery>,
) -> ApiResult<Json<ResultRow>> {
    let zone = load_shown_zone(&state, &member, query.time_zone).await?;
    let all = load_results(&state, member.workspace_id).await?;
    let row = find_result(&all, (id, &turn))?;
    Ok(Json(build_row(&all, row, (zone, Utc::now()))))
}
