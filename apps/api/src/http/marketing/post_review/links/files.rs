use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use kilat_core::domain::error::DomainError;
use uuid::Uuid;

use super::super::super::card_files::{read_card_file, CardQuery};
use super::super::super::moved_files::read_moved_file;
use super::super::super::post_prices::read_post_price;
use super::super::super::posts::{find_open_post, PostView};
use super::super::super::video_files::{read_video_file, FileQuery, FileView};
use super::super::super::video_state::find_video_state;
use super::super::yes::hide_wish;
use super::{load_member, CodeQuery, LinkPostRequest};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::valid_json::ValidJson;
use crate::http::AppState;

const CLOSED_POST: &str = "This post does not wait for your yes now.";

pub fn build_file_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/yes/price", post(read_link_price))
        .route("/yes/video", post(find_link_video))
        .route("/yes/video/{id}", get(read_link_video))
        .route("/yes/files/{id}/{place}", get(read_link_file))
        .route("/yes/cards/{id}/{place}", get(read_link_card))
}

async fn load_asked_member(
    state: &AppState,
    (code, id): (&str, Uuid),
) -> ApiResult<WorkspaceMember> {
    let member = load_member(state, code).await?;
    let post = find_open_post(state, &member, id).await?;
    if !post.is_asked(Utc::now()) {
        return Err(DomainError::NotFound(CLOSED_POST.to_string()).into());
    }
    Ok(member)
}

#[utoipa::path(post, path = "/api/v1/yes/price", tag = "Posts", request_body = LinkPostRequest,
    responses((status = 200, body = PostView, description = "kilat reads the price in the shop again"), (status = 404)))]
pub async fn read_link_price(
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<LinkPostRequest>,
) -> ApiResult<Json<PostView>> {
    let member = load_asked_member(&state, (&body.code, body.id)).await?;
    let Json(mut found) = read_post_price(member, State(state), Path(body.id)).await?;
    found.post = hide_wish(found.post);
    Ok(Json(found))
}

#[utoipa::path(post, path = "/api/v1/yes/video", tag = "Posts", request_body = LinkPostRequest,
    responses((status = 200, body = Option<FileView>), (status = 404)))]
pub async fn find_link_video(
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<LinkPostRequest>,
) -> ApiResult<Json<Option<FileView>>> {
    let member = load_asked_member(&state, (&body.code, body.id)).await?;
    find_video_state(member, State(state), Path(body.id)).await
}

#[utoipa::path(get, path = "/api/v1/yes/video/{id}", tag = "Posts",
    params(("id" = Uuid, Path, description = "Post ID"), CodeQuery),
    responses((status = 200, content_type = "video/mp4"), (status = 206, description = "A part"), (status = 404)))]
pub async fn read_link_video(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Query(query): Query<CodeQuery>,
    headers: HeaderMap,
) -> ApiResult<Response> {
    let member = load_asked_member(&state, (&query.code, id)).await?;
    let query = Query(FileQuery::default());
    read_video_file(member, State(state), Path(id), query, headers).await
}

#[utoipa::path(get, path = "/api/v1/yes/files/{id}/{place}", tag = "Posts",
    params(("id" = Uuid, Path, description = "Post ID"),
           ("place" = usize, Path, description = "The place of the file, from 0"), CodeQuery),
    responses((status = 200, description = "A picture or a clip of a moved post"), (status = 404)))]
pub async fn read_link_file(
    State(state): State<Arc<AppState>>,
    Path((id, place)): Path<(Uuid, usize)>,
    Query(query): Query<CodeQuery>,
    headers: HeaderMap,
) -> ApiResult<Response> {
    let member = load_asked_member(&state, (&query.code, id)).await?;
    let query = Query(FileQuery::default());
    read_moved_file(member, State(state), Path((id, place)), query, headers).await
}

#[utoipa::path(get, path = "/api/v1/yes/cards/{id}/{place}", tag = "Posts",
    params(("id" = Uuid, Path, description = "Post ID"),
           ("place" = usize, Path, description = "The place of the picture, from 0"), CodeQuery),
    responses((status = 200, description = "A picture of a carousel"), (status = 404)))]
pub async fn read_link_card(
    State(state): State<Arc<AppState>>,
    Path((id, place)): Path<(Uuid, usize)>,
    Query(query): Query<CodeQuery>,
) -> ApiResult<Response> {
    let member = load_asked_member(&state, (&query.code, id)).await?;
    let query = Query(CardQuery::default());
    read_card_file(member, State(state), Path((id, place)), query).await
}
