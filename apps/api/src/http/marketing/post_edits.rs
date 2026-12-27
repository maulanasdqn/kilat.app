use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use kilat_core::domain::brand_profile::format_short_text;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::{
    ChangeRequest, Post, PostChange, PostState, PostVersion, PostWords, MAX_IDEA,
};
use kilat_core::domain::post_check::list_open_claims;
use kilat_core::domain::shop::ShopReader;
use serde::Deserialize;
use uuid::Uuid;

use super::post_checks::{find_editable_post, find_own_post, find_ready_post};
use super::post_create::post_writing::{start_writing, take_work_uses, WorkUses};
use super::post_source::load_facts;
use super::posts::left_words::{build_with_own, validate_line};
use super::posts::{build_view, PostView};
use crate::add_body_rules;
use crate::http::access::WorkspaceMember;
use crate::http::domain_rules::post_rules::add_word_fields;
use crate::http::error::ApiResult;
use crate::http::AppState;
use zod_rs::prelude::*;

const CHANGES_USED: &str =
    "kilat changed this post many times. Tap the words to change them yourself.";
const ARTICLE_DONE: &str = "kilat cannot change an article yet. Tap a part to change it yourself.";
const WISH_EMPTY: &str = "Say what kilat must change.";
const BEFORE_EMPTY: &str = "This post has no older words.";

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct WordsRequest {
    #[serde(flatten)]
    pub words: PostWords,
    #[serde(default)]
    pub is_same_change: bool,
}

add_body_rules! {
    WordsRequest => add_word_fields(object()).optional_field("is_same_change", boolean());
}

pub fn validate_changes(state: &AppState, post: &Post) -> Result<(), DomainError> {
    if post.change_count >= state.marketing.posts.max_changes {
        return Err(DomainError::QuotaExceeded(CHANGES_USED.to_string()));
    }
    Ok(())
}

async fn update_before(
    state: &AppState,
    (post, before): (Post, Option<PostVersion>),
) -> ApiResult<Json<PostView>> {
    let changed = Post { before, ..post };
    let posts = &state.marketing.posts.find_service()?.posts;
    posts.save_post(&changed).await?;
    Ok(Json(build_view(state, changed)))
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
        video: post.video.build_proven(&post.proofs),
        problem: None,
        state: PostState::Ready,
        used_at: post.used_at.filter(|_| is_same),
        ..post
    };
    let posts = &state.marketing.posts.find_service()?.posts;
    posts.save_post(&saved).await?;
    Ok(Json(build_view(state, saved)))
}

async fn save_next_words(
    state: &AppState,
    reader: ShopReader,
    (post, words): (Post, PostWords),
) -> ApiResult<Json<PostView>> {
    let before = post.before.clone();
    let mut claims = post.claims.clone();
    claims.extend(before.iter().flat_map(|version| version.claims.clone()));
    let known = Post { claims, ..post };
    let saved = save_words(state, reader, (known, words)).await?;
    update_before(state, (saved.0.post, before)).await
}

#[utoipa::path(put, path = "/api/v1/posts/{id}/words", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")), request_body = WordsRequest,
    responses((status = 200, body = PostView), (status = 400, description = "A part is empty"),
              (status = 409, description = "kilat writes this post now")))]
pub async fn save_post_words(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(body): ValidJson<WordsRequest>,
) -> ApiResult<Json<PostView>> {
    let post = find_editable_post(&state, &member, id).await?;
    let words = post.build_words(&body.words)?;
    let texts = (post.words.build_text(), words.build_text());
    let texts = (post, (texts.0.as_str(), texts.1.as_str()));
    let post = build_with_own(&state, member.workspace_id, texts).await?;
    let reader = member.build_reader()?;
    if body.is_same_change {
        return save_next_words(&state, reader, (post, words)).await;
    }
    save_words(&state, reader, (post, words)).await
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
    update_before(&state, (restored.0.post, version)).await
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
    ValidJson(body): ValidJson<ChangeRequest>,
) -> ApiResult<Json<PostView>> {
    let post = find_own_post(&state, &member, id).await?;
    let setup = &state.marketing.posts;
    let change = (!post.words.is_empty()).then_some(build_wish(&body)?);
    let is_article = post.article.is_some();
    if is_article && change.is_some() {
        return Err(DomainError::AlreadyExists(ARTICLE_DONE.to_string()).into());
    }
    let is_line = change.is_some() && body.change == PostChange::Line;
    if is_line {
        validate_line(&state, (member.workspace_id, &post)).await?;
    } else if change.is_some() {
        validate_changes(&state, &post)?;
    }
    let uses = match change {
        Some(_) => WorkUses::default(),
        None => take_work_uses(&state, &member, (is_article, post.must_get_cards())).await?,
    };
    let is_change = i64::from(change.is_some() && !is_line);
    let started = setup.find_service()?.start_write(post, is_change).await?;
    start_writing(
        &state,
        member.build_reader()?,
        (started.clone(), change, uses),
    );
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
