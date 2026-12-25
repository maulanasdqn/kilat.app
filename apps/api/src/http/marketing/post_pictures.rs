use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use chrono::Utc;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::media::{build_picture_key, MediaObject};
use kilat_core::domain::source_search::format_month;
use serde::Serialize;

use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const MONTHLY_PICTURES: i64 = 200;
const BAD_PICTURE: &str = "Choose a JPG, PNG or WebP picture.";
const TOO_MANY: &str = "You added many pictures this month. Use a product of your shop instead.";

#[derive(Serialize, utoipa::ToSchema)]
pub struct SavedPicture {
    pub image_key: String,
}

pub fn find_picture_type(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        return Some("image/jpeg");
    }
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some("image/png");
    }
    let is_webp = bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP");
    is_webp.then_some("image/webp")
}

#[utoipa::path(post, path = "/api/v1/posts/pictures", tag = "Posts", security(("api_key" = [])),
    request_body(content = Vec<u8>, content_type = "image/jpeg"),
    responses((status = 201, body = SavedPicture), (status = 400, description = "Not a picture")))]
pub async fn save_picture(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    body: Bytes,
) -> ApiResult<(StatusCode, Json<SavedPicture>)> {
    let marketing = &state.marketing;
    marketing.posts.find_service()?;
    let content_type = find_picture_type(&body)
        .ok_or_else(|| DomainError::InvalidInput(BAD_PICTURE.to_string()))?;
    let month = format_month(Utc::now());
    let key = format!("pictures:{}:{month}", member.workspace_id);
    let slots = &marketing.brand_state.searches;
    if !slots.try_take_slot(&key, MONTHLY_PICTURES).await? {
        return Err(DomainError::QuotaExceeded(TOO_MANY.to_string()).into());
    }
    let image_key = build_picture_key(&body);
    let object = MediaObject {
        bytes: body.to_vec(),
        content_type: content_type.to_string(),
    };
    marketing.media.save_object(&image_key, &object).await?;
    let brands = &marketing.brands;
    brands
        .save_subject_picture(member.workspace_id, &image_key)
        .await?;
    Ok((StatusCode::CREATED, Json(SavedPicture { image_key })))
}
