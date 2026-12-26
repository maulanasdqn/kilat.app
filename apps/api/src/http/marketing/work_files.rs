use std::sync::Arc;

use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_TYPE};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use chrono::Utc;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::work_copy::{build_work_key, WorkCopy};
use kilat_core::infrastructure::secret_token::build_token_hash;

use crate::http::error::ApiResult;
use crate::http::AppState;
use crate::work_stream::WorkReader;
use crate::work_zip::count_zip_bytes;

const FILE_LINE: &str = "attachment; filename=\"zonehook-work.zip\"";
pub const PRIVATE_CACHE: &str = "private, no-store";
const OLD_LINK: &str = "This link does not work now. Log in to kilat to see your work, or answer \
    the email that had the link.";

async fn find_copy(state: &AppState, token: &str) -> Result<Option<WorkCopy>, DomainError> {
    let key = build_work_key(&build_token_hash(token));
    let found = state.marketing.media.find_object(&key).await?;
    let copy = found.and_then(|object| serde_json::from_slice::<WorkCopy>(&object.bytes).ok());
    Ok(copy.filter(|copy| copy.ends_at > Utc::now()))
}

#[utoipa::path(get, path = "/api/v1/move/work/{token}", tag = "Plans",
    params(("token" = String, Path, description = "The secret part of the link in the email")),
    responses((status = 200, description = "A zip file with the words, the photos and the clips"),
              (status = 404, description = "The link is wrong or older than 90 days")))]
pub async fn download_work(
    State(state): State<Arc<AppState>>,
    Path(token): Path<String>,
) -> ApiResult<Response> {
    let Some(copy) = find_copy(&state, &token).await? else {
        return Ok((StatusCode::NOT_FOUND, OLD_LINK).into_response());
    };
    let sizes = copy.entries.iter();
    let sizes = sizes.map(|entry| (entry.name.as_str(), entry.get_size().unwrap_or_default()));
    let length = count_zip_bytes(sizes).map_err(DomainError::Internal)?;
    let reader = WorkReader::new(state.marketing.media.clone(), copy.entries);
    let headers = [
        (CONTENT_TYPE, "application/zip".to_string()),
        (CONTENT_LENGTH, length.to_string()),
        (CONTENT_DISPOSITION, FILE_LINE.to_string()),
        (CACHE_CONTROL, PRIVATE_CACHE.to_string()),
    ];
    Ok((headers, Body::from_stream(reader.stream_parts())).into_response())
}
