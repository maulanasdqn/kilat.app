use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::place_words::validate_length;
use kilat_core::domain::post::{Post, PostWords};
use kilat_core::domain::post_place::PostPlace;
use kilat_core::domain::shop::ShopReader;
use serde::Deserialize;
use uuid::Uuid;

use super::post_checks::{find_editable_post, find_own_post, find_ready_post};
use super::post_edits::validate_changes;
use super::post_source::{load_facts, load_request};
use super::posts::{build_view, PostView};
use crate::add_request_schema;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;
use zod_rs::prelude::*;

const WRITE_FAILED: &str = "kilat could not make this shorter. Your words are the same. Try again.";
const WORDS_EMPTY: &str = "Write your words first.";

#[derive(Debug, Deserialize, utoipa::ToSchema, ZodSchema)]
pub struct PlaceText {
    #[zod(max_length(5000))]
    pub text: String,
}

add_request_schema!(PlaceText);

async fn save_place(
    state: &AppState,
    member: &WorkspaceMember,
    (made_from, place, words): (Post, PostPlace, PostWords),
) -> ApiResult<Json<PostView>> {
    let post = find_ready_post(state, member, made_from.id).await?;
    if post.words != made_from.words {
        return Ok(Json(build_view(state, post)));
    }
    let saved = post.build_place_words((place, words));
    let posts = &state.marketing.posts.find_service()?.posts;
    posts.save_post(&saved).await?;
    Ok(Json(build_view(state, saved)))
}

async fn write_short(
    state: &AppState,
    reader: ShopReader,
    (post, place): (&Post, PostPlace),
) -> Result<PostWords, DomainError> {
    let (request, ad) = load_request(state, reader, post).await?;
    let service = state.marketing.posts.find_service()?;
    let source = (&request, ad.as_ref());
    let written = service.write_short(post, source, place).await;
    written.map_err(|error| match error {
        DomainError::Upstream(reason) => {
            tracing::warn!(id = %post.id, %reason, "The writer did not finish the short words.");
            DomainError::WriterSilent(WRITE_FAILED.to_string())
        }
        error => error,
    })
}

#[utoipa::path(post, path = "/api/v1/posts/{id}/places/{place}/short", tag = "Posts",
    security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID"), ("place" = PostPlace, Path, description = "A place")),
    responses((status = 200, body = PostView), (status = 400, description = "kilat found no short words"),
              (status = 402, description = "No changes are left"),
              (status = 502, description = "The writer did not answer")))]
pub async fn create_short_words(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path((id, place)): Path<(Uuid, PostPlace)>,
) -> ApiResult<Json<PostView>> {
    let post = find_own_post(&state, &member, id).await?;
    validate_changes(&state, &post)?;
    let post = Post {
        change_count: post.change_count + 1,
        ..post
    };
    let posts = &state.marketing.posts.find_service()?.posts;
    posts.save_post(&post).await?;
    let reader = member.build_reader()?;
    let work = tokio::spawn(async move {
        let words = write_short(&state, reader, (&post, place)).await?;
        save_place(&state, &member, (post, place, words)).await
    });
    work.await
        .map_err(|error| DomainError::Internal(error.into()))?
}

#[utoipa::path(put, path = "/api/v1/posts/{id}/places/{place}/words", tag = "Posts",
    security(("api_key" = [])), request_body = PlaceText,
    params(("id" = Uuid, Path, description = "Post ID"), ("place" = PostPlace, Path, description = "A place")),
    responses((status = 200, body = PostView), (status = 400, description = "The text is too long")))]
pub async fn save_place_words(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path((id, place)): Path<(Uuid, PostPlace)>,
    ValidJson(body): ValidJson<PlaceText>,
) -> ApiResult<Json<PostView>> {
    let post = find_editable_post(&state, &member, id).await?;
    let words = PostWords::build_plain(&body.text);
    if words.text.is_empty() {
        return Err(DomainError::InvalidInput(WORDS_EMPTY.to_string()).into());
    }
    validate_length(place, &words)?;
    let facts = load_facts(&state, member.build_reader()?, &post).await?;
    if let Some(sentence) = post.find_open_sentence(&words, &facts) {
        let text = format!(
            "kilat does not know if this is true: \"{sentence}\" Take it out, or add it to your post first."
        );
        return Err(DomainError::InvalidInput(text).into());
    }
    save_place(&state, &member, (post, place, words)).await
}
