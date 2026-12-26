use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Utc};
use chrono_tz::Tz;
use kilat_core::domain::post_place::PostPlace;
use kilat_core::domain::post_plan::build_local_time;
use kilat_core::domain::post_result::{ResultNumbers, SavedNumbers};
use kilat_core::domain::result_question::{
    find_asked_result, find_result_way, QuestionStop, ResultWay,
};
use serde::Serialize;
use uuid::Uuid;

use super::post_plans::load_shown_zone;
use super::results::{build_row, find_result, load_results, ResultRow, ZoneQuery};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

#[derive(Serialize, utoipa::ToSchema)]
pub struct NextResult {
    pub post_id: Uuid,
    pub turn: String,
    pub title: String,
    pub image_key: Option<String>,
    pub image_url: Option<String>,
    pub place: PostPlace,
    pub day: String,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct SavedWay {
    pub known: usize,
    pub wanted: usize,
    pub next: NextResult,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct SavedResult {
    #[serde(flatten)]
    pub result: ResultRow,
    pub way: Option<SavedWay>,
}

impl SavedWay {
    fn build(way: ResultWay<'_>, clock: (Tz, DateTime<Utc>)) -> Self {
        let (post, posted) = (&way.next.post, &way.next.posted);
        Self {
            known: way.known,
            wanted: way.wanted,
            next: NextResult {
                post_id: post.id,
                turn: posted.build_turn(),
                title: post.format_short_title(),
                image_key: post.product.image_key.clone(),
                image_url: post.product.image_url.clone(),
                place: posted.place,
                day: build_local_time(posted.posted_at, clock).day,
            },
        }
    }
}

#[utoipa::path(get, path = "/api/v1/results/asked", tag = "Results", security(("api_key" = [])),
    params(ZoneQuery),
    responses((status = 200, body = Option<ResultRow>, description = "The newest post that is one day old and has no numbers. After \"Not now\" on two posts, one question in a week")))]
pub async fn read_asked_result(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Query(query): Query<ZoneQuery>,
) -> ApiResult<Json<Option<ResultRow>>> {
    let zone = load_shown_zone(&state, &member, query.time_zone).await?;
    let owner = member.workspace_id;
    let posts = &state.marketing.posts.find_service()?.posts;
    let (all, stops) = tokio::try_join!(load_results(&state, owner), posts.list_stops(owner))?;
    let now = Utc::now();
    let found = find_asked_result(&all, &stops, now);
    Ok(Json(found.map(|row| build_row(&all, row, (zone, now)))))
}

#[utoipa::path(put, path = "/api/v1/results/{id}/{turn}", tag = "Results", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID"),
           ("turn" = String, Path, description = "The place and the time of the post")),
    request_body = ResultNumbers,
    responses((status = 200, body = SavedResult, description = "kilat saved the numbers"),
              (status = 400, description = "A number is not possible"),
              (status = 404, description = "Not found")))]
pub async fn save_result(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path((id, turn)): Path<(Uuid, String)>,
    ValidJson(numbers): ValidJson<ResultNumbers>,
) -> ApiResult<Json<SavedResult>> {
    numbers.validate()?;
    let owner = member.workspace_id;
    let all = load_results(&state, owner).await?;
    find_result(&all, (id, &turn))?;
    let now = Utc::now();
    let saved = SavedNumbers {
        post_id: id,
        turn: turn.clone(),
        numbers,
        saved_at: now,
    };
    let posts = &state.marketing.posts.find_service()?.posts;
    posts.save_numbers(owner, &saved).await?;
    let zone = load_shown_zone(&state, &member, None).await?;
    let all = load_results(&state, owner).await?;
    let row = find_result(&all, (id, &turn))?;
    let clock = (zone, now);
    let way = find_result_way(&all, row, now).map(|way| SavedWay::build(way, clock));
    Ok(Json(SavedResult {
        result: build_row(&all, row, clock),
        way,
    }))
}

#[utoipa::path(post, path = "/api/v1/results/{id}/{turn}/stop", tag = "Results", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID"),
           ("turn" = String, Path, description = "The place and the time of the post")),
    responses((status = 204, description = "Home does not ask about this post again"),
              (status = 404, description = "Not found")))]
pub async fn stop_result_question(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path((id, turn)): Path<(Uuid, String)>,
) -> ApiResult<StatusCode> {
    let owner = member.workspace_id;
    let all = load_results(&state, owner).await?;
    find_result(&all, (id, &turn))?;
    let stop = QuestionStop {
        post_id: id,
        turn,
        stopped_at: Utc::now(),
    };
    let posts = &state.marketing.posts.find_service()?.posts;
    posts.save_stop(owner, &stop).await?;
    Ok(StatusCode::NO_CONTENT)
}
