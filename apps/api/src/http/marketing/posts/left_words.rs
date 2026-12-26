use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::left_out::WordLine;
use kilat_core::domain::post::{Post, PostWords};
use kilat_core::domain::post_port::{PostFacts, WriteRequest};
use serde::Serialize;
use uuid::Uuid;

use super::super::post_checks::find_ready_post;
use super::{build_view, find_open_post, PostView};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const LINE_CHANGES: i64 = 10;
const LINE_CLEAR: &str = "This post has no word that you leave out.";
const LINES_USED: &str =
    "kilat changed this line many times. Tap the words to change them yourself.";

#[derive(Serialize, utoipa::ToSchema)]
pub struct LeftWords {
    pub words: Vec<String>,
    pub lines: Vec<WordLine>,
}

async fn load_left_out(state: &AppState, id: Uuid) -> Result<(String, Vec<String>), DomainError> {
    let details = state.marketing.brands.find_brand(id).await?.details;
    Ok((details.name, details.left_out))
}

async fn find_left_words(
    state: &AppState,
    (workspace_id, post): (Uuid, &Post),
) -> Result<Vec<String>, DomainError> {
    let (brand, left_out) = load_left_out(state, workspace_id).await?;
    let request = WriteRequest {
        facts: PostFacts {
            brand,
            product: post.product.title.clone(),
            words_of_the_owner: post.idea.clone(),
            ..PostFacts::default()
        },
        question: post.theme.clone().filter(|_| post.question_id.is_some()),
        left_out: post.list_open_parts(&left_out),
        ..WriteRequest::default()
    };
    Ok(request.find_wrong_words(&post.words))
}

pub async fn build_with_own(
    state: &AppState,
    workspace_id: Uuid,
    (post, words): (Post, &PostWords),
) -> Result<Post, DomainError> {
    let (_, left_out) = load_left_out(state, workspace_id).await?;
    let own = post.find_own_parts(words, &left_out);
    Ok(post.build_with_kept(own))
}

pub async fn validate_line(
    state: &AppState,
    (workspace_id, post): (Uuid, &Post),
) -> Result<(), DomainError> {
    let found = find_left_words(state, (workspace_id, post)).await?;
    if found.is_empty() {
        return Err(DomainError::InvalidInput(LINE_CLEAR.to_string()));
    }
    let slots = &state.marketing.brand_state.searches;
    let key = format!("post_lines:{}", post.id);
    if slots.try_take_slot(&key, LINE_CHANGES).await? {
        return Ok(());
    }
    Err(DomainError::QuotaExceeded(LINES_USED.to_string()))
}

#[utoipa::path(get, path = "/api/v1/posts/{id}/left-words", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = LeftWords,
                  description = "The words of the post that the brand leaves out, and the lines that have them. A word that a person wrote or accepted is not here"),
              (status = 404, description = "Not found")))]
pub async fn list_left_words(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<LeftWords>> {
    let post = find_open_post(&state, &member, id).await?;
    let words = find_left_words(&state, (member.workspace_id, &post)).await?;
    let lines = post.words.list_left_lines(&words);
    Ok(Json(LeftWords { words, lines }))
}

#[utoipa::path(post, path = "/api/v1/posts/{id}/left-words", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = PostView, description = "This post can have these words"),
              (status = 404, description = "Not found")))]
pub async fn accept_left_words(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<PostView>> {
    let post = find_ready_post(&state, &member, id).await?;
    let words = find_left_words(&state, (member.workspace_id, &post)).await?;
    let post = post.build_with_kept(words);
    let posts = &state.marketing.posts.find_service()?.posts;
    posts.save_post(&post).await?;
    Ok(Json(build_view(&state, post)))
}
