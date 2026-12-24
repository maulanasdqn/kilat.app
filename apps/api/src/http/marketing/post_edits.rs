use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use kilat_core::domain::brand_profile::format_short_text;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::{ChangeRequest, Post, PostChange, PostState, PostWords, MAX_IDEA};
use kilat_core::domain::post_check::list_open_claims;
use kilat_core::domain::shop::ShopReader;
use uuid::Uuid;

use super::post_create::start_writing;
use super::post_setup::take_post_slot;
use super::post_source::load_facts;
use super::posts::{build_view, find_open_post, PostView};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const STILL_WRITING: &str = "kilat writes this post now. Wait until the words are ready.";
const CHANGES_USED: &str =
    "kilat changed this post many times. Tap the words to change them yourself.";
const WISH_EMPTY: &str = "Say what kilat must change.";
const BEFORE_EMPTY: &str = "This post has no older words.";

pub async fn find_ready_post(
    state: &AppState,
    member: &WorkspaceMember,
    id: Uuid,
) -> ApiResult<Post> {
    let post = find_open_post(state, member, id).await?;
    if post.state == PostState::Writing {
        return Err(DomainError::AlreadyExists(STILL_WRITING.to_string()).into());
    }
    Ok(post)
}

pub async fn save_words(
    state: &AppState,
    reader: ShopReader,
    (post, words): (Post, PostWords),
) -> ApiResult<Json<PostView>> {
    let facts = load_facts(state, reader, &post).await?;
    let is_same = post.words == words;
    let before = if is_same {
        post.before.clone()
    } else {
        post.build_version()
    };
    let saved = Post {
        before,
        claims: list_open_claims(&post, &words, &facts),
        words,
        problem: None,
        state: PostState::Ready,
        used_at: post.used_at.filter(|_| is_same),
        ..post
    };
    let posts = &state.marketing.posts.find_service()?.posts;
    posts.save_post(&saved).await?;
    Ok(Json(build_view(state, saved)))
}

#[utoipa::path(put, path = "/api/v1/posts/{id}/words", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")), request_body = PostWords,
    responses((status = 200, body = PostView), (status = 400, description = "A part is empty"),
              (status = 409, description = "kilat writes this post now")))]
pub async fn save_post_words(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(body): Json<PostWords>,
) -> ApiResult<Json<PostView>> {
    let post = find_ready_post(&state, &member, id).await?;
    let words = body.build_clean()?;
    save_words(&state, member.build_reader()?, (post, words)).await
}

fn build_wish(body: &ChangeRequest) -> Result<ChangeRequest, DomainError> {
    let wish = format_short_text(body.wish.as_deref().unwrap_or_default(), MAX_IDEA);
    if body.change == PostChange::Wish && wish.is_empty() {
        return Err(DomainError::InvalidInput(WISH_EMPTY.to_string()));
    }
    let wish = (body.change == PostChange::Wish).then_some(wish);
    let change = body.change;
    Ok(ChangeRequest { change, wish })
}

#[utoipa::path(post, path = "/api/v1/posts/{id}/before", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = PostView), (status = 404, description = "No older words")))]
pub async fn restore_words(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<PostView>> {
    let post = find_ready_post(&state, &member, id).await?;
    let before = post.before.clone();
    let before = before.ok_or_else(|| DomainError::NotFound(BEFORE_EMPTY.to_string()))?;
    let mut claims = post.claims.clone();
    claims.extend(before.claims);
    let version = post.build_version();
    let known = Post { claims, ..post };
    let restored = save_words(&state, member.build_reader()?, (known, before.words)).await?;
    let restored = Post {
        before: version,
        ..restored.0.post
    };
    let posts = &state.marketing.posts.find_service()?.posts;
    posts.save_post(&restored).await?;
    Ok(Json(build_view(&state, restored)))
}

#[utoipa::path(post, path = "/api/v1/posts/{id}/changes", tag = "Posts",
    security(("api_key" = [])), request_body = ChangeRequest,
    params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = PostView), (status = 402, description = "No changes are left"),
              (status = 409, description = "kilat writes this post now")))]
pub async fn create_change(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(body): Json<ChangeRequest>,
) -> ApiResult<Json<PostView>> {
    let post = find_ready_post(&state, &member, id).await?;
    let setup = &state.marketing.posts;
    let change = (!post.words.is_empty()).then_some(build_wish(&body)?);
    if change.is_none() {
        take_post_slot(&state, member.workspace_id).await?;
    } else if post.change_count >= setup.max_changes {
        return Err(DomainError::QuotaExceeded(CHANGES_USED.to_string()).into());
    }
    let is_change = i64::from(change.is_some());
    let started = setup.find_service()?.start_write(post, is_change).await?;
    start_writing(&state, member.build_reader()?, (started.clone(), change));
    Ok(Json(build_view(&state, started)))
}

#[utoipa::path(delete, path = "/api/v1/posts/{id}", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 204, description = "The post is gone"), (status = 404, description = "Not found"),
              (status = 409, description = "kilat writes this post now")))]
pub async fn delete_post(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    find_ready_post(&state, &member, id).await?;
    let posts = &state.marketing.posts.find_service()?.posts;
    posts.delete_post(member.workspace_id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
