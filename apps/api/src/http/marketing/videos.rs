use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::IntoResponse;
use axum::Json;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::media::build_video_key;
use kilat_core::domain::video::Video;
use serde::Deserialize;
use uuid::Uuid;

use super::{build_missing_error, ListQuery};
use crate::add_body_rules;
use crate::http::auth::AuthenticatedTenant;
use crate::http::body_rules::build_uuid_rule;
use crate::http::error::{ApiError, ApiResult};
use crate::http::AppState;
use zod_rs::prelude::*;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct CreateVideoRequest {
    pub product_id: Uuid,
    pub technique_id: Uuid,
}

add_body_rules! {
    CreateVideoRequest => object().field("product_id", build_uuid_rule()).field("technique_id", build_uuid_rule());
}

#[utoipa::path(post, path = "/api/v1/videos", tag = "Marketing",
    security(("api_key" = [])), request_body = CreateVideoRequest,
    responses((status = 202, body = Video), (status = 402, description = "Daily limit reached"),
        (status = 404, description = "Not found")))]
pub async fn create_video(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<CreateVideoRequest>,
) -> ApiResult<(StatusCode, Json<Video>)> {
    let marketing = &state.marketing;
    let tenant_id = tenant.0.id;
    let product = marketing
        .repository
        .find_product(tenant_id, body.product_id)
        .await?
        .ok_or_else(|| build_missing_error("product", body.product_id))?;
    let technique = marketing
        .repository
        .find_technique(tenant_id, body.technique_id)
        .await?
        .ok_or_else(|| build_missing_error("technique", body.technique_id))?;
    let limit = marketing.daily_video_limit;
    if marketing.videos.count_last_day(tenant_id).await? >= limit {
        let message = format!("The limit is {limit} videos in 24 hours. Try again later.");
        return Err(DomainError::QuotaExceeded(message).into());
    }
    let video = marketing.videos.create(&product, &technique).await?;
    if let Err(err) = marketing.video_queue.enqueue_video(video.id).await {
        let reason = format!("The video did not go into the queue: {err}. Create the video again.");
        marketing.videos.set_failed(video.id, &reason).await?;
        return Err(err.into());
    }
    Ok((StatusCode::ACCEPTED, Json(video)))
}

#[utoipa::path(get, path = "/api/v1/videos", tag = "Marketing",
    security(("api_key" = [])), params(ListQuery),
    responses((status = 200, body = Vec<Video>)))]
pub async fn list_videos(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    Query(query): Query<ListQuery>,
) -> ApiResult<Json<Vec<Video>>> {
    let videos = &state.marketing.videos;
    Ok(Json(videos.list(tenant.0.id, query.row_limit()).await?))
}

#[utoipa::path(get, path = "/api/v1/videos/{id}", tag = "Marketing",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Video ID")),
    responses((status = 200, body = Video), (status = 404, description = "Not found")))]
pub async fn get_video(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Video>> {
    Ok(Json(find_owned(&state, tenant.0.id, id).await?))
}

#[utoipa::path(get, path = "/api/v1/videos/{id}/file", tag = "Marketing",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Video ID")),
    responses((status = 200, content_type = "video/mp4"), (status = 404, description = "Not ready")))]
pub async fn get_video_file(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, ApiError> {
    let video = find_owned(&state, tenant.0.id, id).await?;
    let file_name = video
        .file_name
        .ok_or_else(|| build_missing_error("file of video", id))?;
    let key = build_video_key(&file_name);
    let found = state.marketing.media.find_object(&key).await?;
    let object = found.ok_or_else(|| build_missing_error("file of video", id))?;
    Ok(([(header::CONTENT_TYPE, "video/mp4")], object.bytes))
}

async fn find_owned(state: &AppState, tenant_id: Uuid, id: Uuid) -> Result<Video, DomainError> {
    let video = state.marketing.videos.find(tenant_id, id).await?;
    video.ok_or_else(|| build_missing_error("video", id))
}
