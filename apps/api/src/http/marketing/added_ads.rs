use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::Json;
use chrono::Utc;
use kilat_core::domain::added_ad::{build_added_key, validate_added_words, AddedAd};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::marketing::{Ad, AdDraft};
use kilat_core::domain::media::MediaObject;
use kilat_core::domain::shop::ShopReader;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::lost_ads::delete_free_picture;
use crate::add_body_rules;
use crate::http::access::WorkspaceMember;
use crate::http::body_rules::{build_line_rule, build_long_rule};
use crate::http::error::ApiResult;
use crate::http::marketing::build_missing_error;
use crate::http::marketing::post_pictures::{find_picture_type, take_picture_turn, BAD_PICTURE};
use crate::http::marketing::post_source::has_ad_words;
use crate::http::AppState;
use zod_rs::prelude::*;

const MIN_WORDS: usize = 3;
const WORDS_FIRST: &str = "Write what the ad says. Use 3 words or more.";

#[derive(Deserialize, utoipa::ToSchema)]
pub struct AddedWords {
    #[serde(default)]
    pub brand: String,
    pub words: String,
}

add_body_rules! {
    AddedWords => object().field("words", build_long_rule()).optional_field("brand", build_line_rule());
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct AddedView {
    pub ad: Ad,
    pub has_words: bool,
}

pub fn build_problem(text: &str) -> DomainError {
    DomainError::InvalidInput(text.to_string())
}

fn is_short(details: &AdDraft) -> bool {
    let body = details.body.as_deref().unwrap_or_default();
    body.contains(&details.title) && body.split_whitespace().count() < MIN_WORDS
}

fn is_readable(details: &AdDraft) -> bool {
    let is_name = details.body.is_none() && details.brand.as_ref() == Some(&details.title);
    !is_name && !is_short(details) && has_ad_words(details)
}

pub async fn find_open_ad(
    state: &AppState,
    reader: ShopReader,
    id: Uuid,
) -> Result<Option<Ad>, DomainError> {
    let marketing = &state.marketing;
    let found = marketing.repository.find_ad(reader.catalog_id, id).await?;
    if found.is_some() {
        return Ok(found);
    }
    let added = &marketing.boards.added;
    let found = added.find_added(reader.workspace_id, id).await?;
    Ok(found.map(|ad| ad.build_ad(Utc::now())))
}

pub async fn save_added_picture(
    state: &AppState,
    workspace_id: Uuid,
    bytes: &[u8],
) -> Result<String, DomainError> {
    let content_type = find_picture_type(bytes).ok_or_else(|| build_problem(BAD_PICTURE))?;
    let key = build_added_key(workspace_id, bytes);
    let object = MediaObject {
        bytes: bytes.to_vec(),
        content_type: content_type.to_string(),
    };
    state.marketing.media.save_object(&key, &object).await?;
    Ok(key)
}

pub async fn save_new_ad(state: &AppState, ad: AddedAd) -> Result<Json<AddedView>, DomainError> {
    let added = &state.marketing.boards.added;
    let ad = match added.find_added(ad.workspace_id, ad.id).await? {
        Some(old) => ad.merge_old(old),
        None => ad,
    };
    save_ad(state, ad).await
}

async fn save_ad(state: &AppState, ad: AddedAd) -> Result<Json<AddedView>, DomainError> {
    state.marketing.boards.added.save_added(&ad).await?;
    Ok(Json(AddedView {
        has_words: is_readable(&ad.details),
        ad: ad.build_ad(Utc::now()),
    }))
}

async fn find_own_ad(state: &AppState, workspace_id: Uuid, id: Uuid) -> ApiResult<AddedAd> {
    let added = &state.marketing.boards.added;
    let found = added.find_added(workspace_id, id).await?;
    found.ok_or_else(|| build_missing_error("ad", id).into())
}

async fn save_screenshot(state: &AppState, workspace_id: Uuid, bytes: &[u8]) -> ApiResult<String> {
    find_picture_type(bytes).ok_or_else(|| build_problem(BAD_PICTURE))?;
    take_picture_turn(state, workspace_id).await?;
    Ok(save_added_picture(state, workspace_id, bytes).await?)
}

#[utoipa::path(post, path = "/api/v1/ads/added/pictures", tag = "Folders", security(("api_key" = [])),
    request_body(content = Vec<u8>, content_type = "image/jpeg"),
    responses((status = 200, body = AddedView, description = "An ad with this screenshot. It has no words yet"),
              (status = 400, description = "Not a picture")))]
pub async fn add_screenshot(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    body: Bytes,
) -> ApiResult<Json<AddedView>> {
    let key = save_screenshot(&state, member.workspace_id, &body).await?;
    let ad = AddedAd::build_picture(member.workspace_id, &key, Utc::now());
    Ok(save_new_ad(&state, ad).await?)
}

#[utoipa::path(get, path = "/api/v1/ads/added/{id}", tag = "Folders", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Ad ID")),
    responses((status = 200, body = AddedView), (status = 404, description = "Not found")))]
pub async fn find_added_ad(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<AddedView>> {
    let ad = find_own_ad(&state, member.workspace_id, id).await?;
    Ok(Json(AddedView {
        has_words: is_readable(&ad.details),
        ad: ad.build_ad(Utc::now()),
    }))
}

#[utoipa::path(put, path = "/api/v1/ads/added/{id}/picture", tag = "Folders", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Ad ID")),
    request_body(content = Vec<u8>, content_type = "image/jpeg"),
    responses((status = 200, body = AddedView, description = "The ad has the new picture"),
              (status = 400, description = "Not a picture"), (status = 404, description = "Not found")))]
pub async fn replace_ad_picture(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    body: Bytes,
) -> ApiResult<Json<AddedView>> {
    let ad = find_own_ad(&state, member.workspace_id, id).await?;
    let key = save_screenshot(&state, member.workspace_id, &body).await?;
    let old = ad.image_key.clone().filter(|old| *old != key);
    let view = save_ad(&state, AddedAd::build_with_picture(ad, key, Utc::now())).await?;
    if let Some(old) = old {
        delete_free_picture(&state, &old).await?;
    }
    Ok(view)
}

#[utoipa::path(put, path = "/api/v1/ads/added/{id}", tag = "Folders", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Ad ID")), request_body = AddedWords,
    responses((status = 200, body = AddedView, description = "The ad has the words of the person. Save it to a board to keep it"),
              (status = 400, description = "The words are missing"),
              (status = 404, description = "Not found")))]
pub async fn save_ad_words(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(body): ValidJson<AddedWords>,
) -> ApiResult<Json<AddedView>> {
    validate_added_words(&body.words)?;
    let ad = find_own_ad(&state, member.workspace_id, id).await?;
    let ad = ad.build_with_words((&body.brand, &body.words), Utc::now());
    if !is_readable(&ad.details) {
        return Err(build_problem(WORDS_FIRST).into());
    }
    Ok(save_ad(&state, ad).await?)
}
