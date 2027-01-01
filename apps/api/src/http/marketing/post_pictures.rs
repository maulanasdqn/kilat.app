use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::Utc;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::media::{build_picture_key, MediaObject};
use kilat_core::domain::post::Post;
use kilat_core::domain::post_picture::PictureChoice;
use kilat_core::domain::source_search::format_month;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::post_checks::find_own_post;
use super::post_subject::save_web_picture;
use super::posts::{build_view, PostView};
use crate::add_request_schema;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;
use zod_rs::prelude::*;

const MONTHLY_PICTURES: i64 = 200;
pub const BAD_PICTURE: &str = "Choose a JPG, PNG or WebP picture.";
const PICTURE_LOST: &str = "kilat does not have this picture any more. Choose a different one.";
const PHOTO_LOST: &str = "Your shop did not send this photo. Try again, or choose a different one.";
const TOO_MANY: &str = "You added many pictures this month. Use a product of your shop instead.";

#[derive(Serialize, utoipa::ToSchema)]
pub struct SavedPicture {
    pub image_key: String,
}

#[derive(Deserialize, utoipa::ToSchema, ZodSchema)]
pub struct PictureRequest {
    #[zod(max_length(16384))]
    pub image_key: String,
}

add_request_schema!(PictureRequest);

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

pub async fn take_picture_turn(state: &AppState, workspace_id: Uuid) -> Result<(), DomainError> {
    let month = format_month(Utc::now());
    let key = format!("pictures:{workspace_id}:{month}");
    let slots = &state.marketing.brand_state.searches;
    if slots.try_take_slot(&key, MONTHLY_PICTURES).await? {
        return Ok(());
    }
    Err(DomainError::QuotaExceeded(TOO_MANY.to_string()))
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
    take_picture_turn(&state, member.workspace_id).await?;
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

pub(super) async fn load_photo(
    state: &AppState,
    (post, key): (&Post, &str),
) -> Result<Option<MediaObject>, DomainError> {
    let media = &state.marketing.media;
    let saved = media.find_object(key).await?;
    let Some(url) = post.product.find_shop_photo(key) else {
        return Ok(saved);
    };
    if saved.is_some() {
        return Ok(saved);
    }
    state.marketing.images.save_link(url).await?;
    media.find_object(key).await
}

pub(super) async fn validate_picture(
    state: &AppState,
    (workspace_id, post): (Uuid, &Post),
    key: &str,
) -> ApiResult<()> {
    let subject = &state
        .marketing
        .brands
        .find_brand(workspace_id)
        .await?
        .subject;
    let choice = PictureChoice::build(&post.product, subject.list_pictures(&[]));
    if !choice.has_picture(key) {
        return Err(DomainError::InvalidInput(PICTURE_LOST.to_string()).into());
    }
    save_web_picture(state, (subject, key)).await?;
    if let Some(url) = post.product.find_shop_photo(key) {
        let saved = state.marketing.images.save_link(url).await;
        saved.map_err(|error| {
            tracing::warn!(%error, "A photo of a product was not saved.");
            DomainError::InvalidInput(PHOTO_LOST.to_string())
        })?;
    }
    Ok(())
}

#[utoipa::path(get, path = "/api/v1/posts/{id}/pictures", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = PictureChoice, description = "The own pictures of the brand, and the photos of the product"),
              (status = 404, description = "Not found")))]
pub async fn list_post_pictures(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<PictureChoice>> {
    let post = find_own_post(&state, &member, id).await?;
    let brand = state.marketing.brands.find_brand(member.workspace_id);
    let rows = brand.await?.subject.list_pictures(&[]);
    Ok(Json(PictureChoice::build(&post.product, rows)))
}

async fn update_scene_pictures(
    state: &AppState,
    (workspace_id, post): (Uuid, &Post),
    new: &str,
) -> Result<(), DomainError> {
    let Some(old) = post.product.image_key.as_deref().filter(|old| *old != new) else {
        return Ok(());
    };
    let Ok(scenes) = state.marketing.post_videos.find_scenes() else {
        return Ok(());
    };
    if let Some(video) = scenes.find_scenes(workspace_id, post.id).await? {
        let video = video.build_with_picture((old, new), Utc::now());
        scenes.save_scenes(workspace_id, &video).await?;
    }
    Ok(())
}

#[utoipa::path(put, path = "/api/v1/posts/{id}/picture", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")), request_body = PictureRequest,
    responses((status = 200, body = PostView, description = "The post has the new picture. The words and the plan stay the same"),
              (status = 400, description = "kilat does not have this picture"),
              (status = 409, description = "The post went out, or kilat writes it now")))]
pub async fn save_post_picture(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(body): ValidJson<PictureRequest>,
) -> ApiResult<Json<PostView>> {
    let post = find_own_post(&state, &member, id).await?;
    post.validate_new_picture(Utc::now())?;
    validate_picture(&state, (member.workspace_id, &post), &body.image_key).await?;
    let owner = (member.workspace_id, &post);
    update_scene_pictures(&state, owner, &body.image_key).await?;
    let changed = post.build_with_picture(&body.image_key);
    let posts = &state.marketing.posts.find_service()?.posts;
    posts.save_post(&changed).await?;
    Ok(Json(build_view(&state, changed)))
}
