use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use kilat_core::domain::article::ArticleWords;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_port::PostDraft;
use uuid::Uuid;
use zod_rs::prelude::*;

use super::super::credits::save_work_end;
use super::super::post_checks::{find_editable_post, find_own_post};
use super::super::post_create::post_writing::{start_writing, WorkUses};
use super::super::post_edits::save_words;
use super::super::post_setup::take_post_slot;
use super::super::posts::left_words::build_with_own;
use super::super::posts::{build_view, PostView};
use super::carousel_checks::validate_card_source;
use crate::add_body_rules;
use crate::http::access::WorkspaceMember;
use crate::http::body_rules::{build_line_rule, build_long_rule, LIST_LIMIT};
use crate::http::error::ApiResult;
use crate::http::valid_json::ValidJson;
use crate::http::AppState;

const ARTICLE_MISSING: &str = "This post is not an article.";

fn build_part_rules() -> ObjectSchema {
    object()
        .optional_field("heading", build_line_rule())
        .optional_field("text", build_long_rule())
}

add_body_rules! {
    ArticleWords => object()
        .field("title", build_line_rule())
        .field("parts", array(build_part_rules()).max(LIST_LIMIT));
}

async fn create_copy(
    state: &AppState,
    workspace_id: Uuid,
    source: Post,
) -> Result<(Post, bool), DomainError> {
    let posts = &state.marketing.posts.find_service()?.posts;
    let draft = PostDraft::build_article(&source);
    let created = posts.create_post(workspace_id, &draft).await?;
    let first = posts.find_copy(workspace_id, (source.id, true)).await?;
    if let Some(first) = first.filter(|first| first.id != created.id) {
        posts.delete_post(workspace_id, created.id).await?;
        return Ok((first, false));
    }
    let copy = Post {
        kept_words: source.kept_words,
        proofs: source.proofs,
        ..created
    };
    if let Err(error) = posts.save_post(&copy).await {
        posts.delete_post(workspace_id, copy.id).await?;
        return Err(error);
    }
    Ok((copy, true))
}

#[utoipa::path(get, path = "/api/v1/posts/{id}/article/copy", tag = "Posts",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = Option<PostView>, description = "The article of the same idea, or null")))]
pub async fn find_article_copy(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Option<PostView>>> {
    let posts = &state.marketing.posts.find_service()?.posts;
    let copy = posts.find_copy(member.workspace_id, (id, true)).await?;
    Ok(Json(copy.map(|copy| build_view(&state, copy))))
}

#[utoipa::path(post, path = "/api/v1/posts/{id}/article/copy", tag = "Posts",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = PostView, description = "This idea has an article. This costs no credits"),
              (status = 202, body = PostView, description = "A new draft. kilat writes the article"),
              (status = 400, description = "A sentence of the post has no source"),
              (status = 402, description = "Not enough credits"),
              (status = 503, description = "kilat does not write articles yet")))]
pub async fn create_article_copy(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<(StatusCode, Json<PostView>)> {
    let source = find_own_post(&state, &member, id).await?;
    validate_card_source(&source)?;
    let posts = &state.marketing.posts.find_service()?.posts;
    let copy = (id, true);
    if let Some(copy) = posts.find_copy(member.workspace_id, copy).await? {
        return Ok((StatusCode::OK, Json(build_view(&state, copy))));
    }
    let reader = member.build_reader()?;
    let use_id = take_post_slot(&state, &member, true).await?;
    let created = create_copy(&state, member.workspace_id, source).await;
    let is_new = created.as_ref().is_ok_and(|(_, is_new)| *is_new);
    if !is_new {
        save_work_end(&state, (use_id, false)).await;
    }
    let (copy, _) = created?;
    let view = Json(build_view(&state, copy.clone()));
    if !is_new {
        return Ok((StatusCode::OK, view));
    }
    let uses = WorkUses {
        post: use_id,
        cards: None,
    };
    start_writing(&state, reader, (copy, None, uses));
    Ok((StatusCode::ACCEPTED, view))
}

#[utoipa::path(put, path = "/api/v1/posts/{id}/article", tag = "Posts",
    security(("api_key" = [])), request_body = ArticleWords,
    params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = PostView), (status = 400, description = "No title or no text"),
              (status = 404, description = "This post is not an article"),
              (status = 409, description = "kilat writes this article now")))]
pub async fn save_article(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(body): ValidJson<ArticleWords>,
) -> ApiResult<Json<PostView>> {
    let post = find_editable_post(&state, &member, id).await?;
    let work = post.article.clone();
    let work = work.ok_or_else(|| DomainError::NotFound(ARTICLE_MISSING.to_string()))?;
    let article = body.build_clean()?;
    let words = article.build_words();
    let texts = (post.words.build_text(), words.build_text());
    let texts = (post, (texts.0.as_str(), texts.1.as_str()));
    let post = build_with_own(&state, member.workspace_id, texts).await?;
    let post = Post {
        article: Some(work.build_with(&article)),
        ..post
    };
    save_words(&state, member.build_reader()?, (post, words)).await
}
