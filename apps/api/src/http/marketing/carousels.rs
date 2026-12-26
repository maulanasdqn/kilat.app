use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::Utc;
use kilat_core::domain::card_color::{list_card_colors, CardColor};
use kilat_core::domain::carousel::{CardWords, Carousel};
use kilat_core::domain::credit::WorkKind;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::{Post, PostState};
use kilat_core::domain::shop::ShopReader;
use kilat_video::card_picture::can_show_text;
use serde::Deserialize;
use uuid::Uuid;

use super::credits::save_work_end;
use super::post_checks::find_own_post;
use super::post_setup::take_work_slot;
use super::post_source::load_request;
use super::posts::{build_view, PostView};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const POST_OPEN: &str = "Check the sentences of your post first.";
const STILL_WRITING: &str = "kilat makes these pictures now. Wait until they are ready.";
const CARDS_MISSING: &str = "This post has no carousel.";

#[derive(Deserialize, utoipa::ToSchema)]
pub struct UseRequest {
    pub is_used: bool,
}

async fn load_look(
    state: &AppState,
    workspace_id: Uuid,
) -> Result<(String, Vec<CardColor>), DomainError> {
    let details = state
        .marketing
        .brands
        .find_brand(workspace_id)
        .await?
        .details;
    Ok((details.name, list_card_colors(&details.colors)))
}

pub(super) async fn save_carousel(
    state: &AppState,
    (post, carousel): (Post, Carousel),
) -> Result<Post, DomainError> {
    let saved = Post {
        carousel: Some(carousel),
        ..post
    };
    let posts = &state.marketing.posts.find_service()?.posts;
    posts.save_post(&saved).await?;
    Ok(saved)
}

pub(super) async fn find_carousel_post(
    state: &AppState,
    member: &WorkspaceMember,
    id: Uuid,
) -> ApiResult<(Post, Carousel)> {
    let post = find_own_post(state, member, id).await?;
    let carousel = post.carousel.clone();
    let carousel = carousel.filter(|carousel| !carousel.cards.is_empty());
    let carousel = carousel.ok_or_else(|| DomainError::NotFound(CARDS_MISSING.to_string()))?;
    Ok((post, carousel))
}

pub(super) async fn find_open_carousel(
    state: &AppState,
    member: &WorkspaceMember,
    id: Uuid,
) -> ApiResult<(Post, Carousel)> {
    let (post, carousel) = find_carousel_post(state, member, id).await?;
    post.validate_new_picture(Utc::now())?;
    if carousel.state == PostState::Writing {
        return Err(DomainError::AlreadyExists(STILL_WRITING.to_string()).into());
    }
    Ok((post, carousel))
}

async fn write_cards(
    state: &AppState,
    reader: ShopReader,
    post: &Post,
) -> Result<Vec<CardWords>, DomainError> {
    let source = Post {
        ad_id: None,
        like_id: None,
        opening: None,
        ..post.clone()
    };
    let (request, _) = load_request(state, reader, &source).await?;
    let service = state.marketing.posts.find_service()?;
    service.write_cards(post, &request, &can_show_text).await
}

async fn save_written_cards(
    state: &AppState,
    reader: ShopReader,
    post: &Post,
) -> Result<bool, DomainError> {
    let written = write_cards(state, reader, post).await;
    let posts = &state.marketing.posts.find_service()?.posts;
    let found = posts.find_post(reader.workspace_id, post.id).await?;
    let started = post.carousel.as_ref().map(|carousel| carousel.started_at);
    let carousel = found.as_ref().and_then(|found| found.carousel.clone());
    let carousel = carousel.filter(|carousel| Some(carousel.started_at) == started);
    let (Some(found), Some(carousel)) = (found, carousel) else {
        return Ok(false);
    };
    let (carousel, is_done) = match written {
        Ok(words) => (carousel.build_written(words), true),
        Err(error) => {
            tracing::warn!(id = %post.id, %error, "The writer did not finish a carousel.");
            (carousel.build_failed(), false)
        }
    };
    save_carousel(state, (found, carousel)).await?;
    Ok(is_done)
}

fn start_cards(state: &Arc<AppState>, reader: ShopReader, (post, use_id): (Post, Option<Uuid>)) {
    let state = state.clone();
    tokio::spawn(async move {
        let finished = save_written_cards(&state, reader, &post).await;
        let is_done = finished.unwrap_or_else(|error| {
            tracing::error!(id = %post.id, %error, "A carousel was not saved.");
            false
        });
        save_work_end(&state, (use_id, is_done)).await;
    });
}

#[utoipa::path(post, path = "/api/v1/posts/{id}/carousel", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 202, body = PostView, description = "kilat writes 4 to 6 pictures"),
              (status = 400, description = "A sentence of the post has no source"),
              (status = 402, description = "Not enough credits"),
              (status = 409, description = "The post went out, or kilat makes the pictures now")))]
pub async fn create_carousel(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<(StatusCode, Json<PostView>)> {
    let post = find_own_post(&state, &member, id).await?;
    if post.words.is_empty() || !post.claims.is_empty() {
        return Err(DomainError::InvalidInput(POST_OPEN.to_string()).into());
    }
    post.validate_new_picture(Utc::now())?;
    let old = post.carousel.clone();
    if old
        .as_ref()
        .is_some_and(|old| old.state == PostState::Writing)
    {
        return Err(DomainError::AlreadyExists(STILL_WRITING.to_string()).into());
    }
    let reader = member.build_reader()?;
    let (brand, colors) = load_look(&state, member.workspace_id).await?;
    let use_id = take_work_slot(&state, &member, WorkKind::Carousel).await?;
    let carousel = Carousel::start(old.as_ref(), (&brand, colors), Utc::now());
    let post = match save_carousel(&state, (post, carousel)).await {
        Ok(post) => post,
        Err(error) => {
            save_work_end(&state, (use_id, false)).await;
            return Err(error.into());
        }
    };
    start_cards(&state, reader, (post.clone(), use_id));
    Ok((StatusCode::ACCEPTED, Json(build_view(&state, post))))
}

#[utoipa::path(post, path = "/api/v1/posts/{id}/carousel/look", tag = "Posts",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = PostView, description = "The same words with different colors. This costs no credits"),
              (status = 409, description = "The post went out")))]
pub async fn create_new_look(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<PostView>> {
    let (post, carousel) = find_open_carousel(&state, &member, id).await?;
    let (_, colors) = load_look(&state, member.workspace_id).await?;
    let changed = carousel.build_new_look(colors);
    let post = save_carousel(&state, (post, changed)).await?;
    Ok(Json(build_view(&state, post)))
}

#[utoipa::path(put, path = "/api/v1/posts/{id}/carousel/use", tag = "Posts",
    security(("api_key" = [])), request_body = UseRequest,
    params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = PostView, description = "The post uses the carousel, or its one picture"),
              (status = 409, description = "The post went out")))]
pub async fn save_carousel_use(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(body): ValidJson<UseRequest>,
) -> ApiResult<Json<PostView>> {
    let (post, carousel) = find_open_carousel(&state, &member, id).await?;
    let changed = Carousel {
        is_used: body.is_used,
        ..carousel
    };
    let post = save_carousel(&state, (post, changed)).await?;
    Ok(Json(build_view(&state, post)))
}
