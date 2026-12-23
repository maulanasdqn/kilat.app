use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use axum::Json;
use kilat_core::application::image_mirror::{ImageMirror, MirrorReport};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::media::is_public_key;
use serde::Deserialize;
use uuid::Uuid;

use crate::http::auth::AuthenticatedTenant;
use crate::http::error::ApiResult;
use crate::http::AppState;

const IMMUTABLE_CACHE: &str = "public, max-age=31536000, immutable";
const DEFAULT_MIRROR_ROWS: i64 = 100;
const MAX_MIRROR_ROWS: i64 = 1000;
pub const COLLECT_MIRROR_ROWS: i64 = 200;

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct MirrorQuery {
    pub limit: Option<i64>,
}

#[utoipa::path(get, path = "/api/v1/media/{key}", tag = "Media",
    params(("key" = String, Path, description = "Image key, such as images/<sha256>")),
    responses((status = 200, description = "The stored image"), (status = 404, description = "Not found")))]
pub async fn get_media(
    State(state): State<Arc<AppState>>,
    Path(key): Path<String>,
) -> ApiResult<Response> {
    if !is_public_key(&key) {
        return Err(DomainError::NotFound(format!("media {key}")).into());
    }
    let found = state.marketing.media.find_object(&key).await?;
    let object = found.ok_or_else(|| DomainError::NotFound(format!("media {key}")))?;
    let headers = [
        (CONTENT_TYPE, object.content_type),
        (CACHE_CONTROL, IMMUTABLE_CACHE.to_string()),
    ];
    Ok((headers, object.bytes).into_response())
}

#[utoipa::path(post, path = "/api/v1/media/mirror", tag = "Media", security(("api_key" = [])),
    params(MirrorQuery), responses((status = 200, body = MirrorReport)))]
pub async fn save_images(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    Query(query): Query<MirrorQuery>,
) -> ApiResult<Json<MirrorReport>> {
    let limit = query
        .limit
        .unwrap_or(DEFAULT_MIRROR_ROWS)
        .clamp(1, MAX_MIRROR_ROWS);
    let report = state
        .marketing
        .images
        .save_images(tenant.0.id, limit)
        .await?;
    Ok(Json(report))
}

pub fn start_image_copy(images: Arc<ImageMirror>, tenant_id: Uuid) {
    tokio::spawn(async move {
        match images.save_images(tenant_id, COLLECT_MIRROR_ROWS).await {
            Ok(report) => tracing::info!(
                saved = report.saved,
                failed = report.failed,
                "Saved collected images."
            ),
            Err(err) => tracing::warn!(error = %err, "Did not save collected images."),
        }
    });
}
