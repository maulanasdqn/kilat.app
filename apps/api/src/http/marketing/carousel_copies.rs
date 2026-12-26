use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::Utc;
use kilat_core::domain::carousel::Carousel;
use kilat_core::domain::credit::WorkKind;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::{Post, PostState};
use kilat_core::domain::post_port::PostDraft;
use uuid::Uuid;

use super::super::carousels::{save_carousel, start_cards};
use super::super::credits::save_work_end;
use super::super::post_checks::find_own_post;
use super::super::post_setup::take_work_slot;
use super::super::posts::{build_view, PostView};
use super::carousel_checks::{load_look, validate_card_source};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

fn build_copied(source: Post, created: Post) -> Post {
    Post {
        state: PostState::Ready,
        words: source.words,
        place_words: source.place_words,
        kept_words: source.kept_words,
        proofs: source.proofs,
        change_count: source.change_count,
        ..created
    }
}

async fn create_copy(
    state: &AppState,
    member: &WorkspaceMember,
    source: Post,
) -> Result<(Post, bool), DomainError> {
    let posts = &state.marketing.posts.find_service()?.posts;
    let (brand, colors) = load_look(state, member.workspace_id).await?;
    let draft = PostDraft::build_copy(&source);
    let created = posts.create_post(member.workspace_id, &draft).await?;
    let id = created.id;
    let first = posts
        .find_copy(member.workspace_id, (source.id, false))
        .await?;
    if let Some(first) = first.filter(|first| first.id != id) {
        posts.delete_post(member.workspace_id, id).await?;
        return Ok((first, false));
    }
    let carousel = Carousel::start(None, (&brand, colors), Utc::now());
    let saved = save_carousel(state, (build_copied(source, created), carousel)).await;
    if saved.is_err() {
        posts.delete_post(member.workspace_id, id).await?;
    }
    Ok((saved?, true))
}

#[utoipa::path(get, path = "/api/v1/posts/{id}/carousel/copy", tag = "Posts",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = Option<PostView>, description = "The carousel of the same idea, or null")))]
pub async fn find_carousel_copy(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Option<PostView>>> {
    let posts = &state.marketing.posts.find_service()?.posts;
    let copy = posts.find_copy(member.workspace_id, (id, false)).await?;
    Ok(Json(copy.map(|copy| build_view(&state, copy))))
}

#[utoipa::path(post, path = "/api/v1/posts/{id}/carousel/copy", tag = "Posts",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = PostView, description = "This idea has a carousel. This costs no credits"),
              (status = 202, body = PostView, description = "A new draft with the same words. kilat makes its pictures"),
              (status = 400, description = "A sentence of the post has no source"),
              (status = 402, description = "Not enough credits")))]
pub async fn create_carousel_copy(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<(StatusCode, Json<PostView>)> {
    let source = find_own_post(&state, &member, id).await?;
    validate_card_source(&source)?;
    let posts = &state.marketing.posts.find_service()?.posts;
    if let Some(copy) = posts.find_copy(member.workspace_id, (id, false)).await? {
        return Ok((StatusCode::OK, Json(build_view(&state, copy))));
    }
    let reader = member.build_reader()?;
    let use_id = take_work_slot(&state, &member, WorkKind::Carousel).await?;
    let created = create_copy(&state, &member, source).await;
    let is_new = created.as_ref().is_ok_and(|(_, is_new)| *is_new);
    if !is_new {
        save_work_end(&state, (use_id, false)).await;
    }
    let (copy, _) = created?;
    if !is_new {
        return Ok((StatusCode::OK, Json(build_view(&state, copy))));
    }
    start_cards(&state, reader, (copy.clone(), use_id));
    Ok((StatusCode::ACCEPTED, Json(build_view(&state, copy))))
}
