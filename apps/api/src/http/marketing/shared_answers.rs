use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use kilat_core::domain::board_answer::{validate_comment, AnswerDraft, AnswerKind, CommentDraft};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::folder::Folder;
use serde::Deserialize;
use uuid::Uuid;

use super::shared::find_open_folder;
use crate::add_body_rules;
use crate::http::accounts::find_address;
use crate::http::body_rules::build_uuid_rule;
use crate::http::error::ApiResult;
use crate::http::AppState;
use zod_rs::prelude::*;

const BOARD_FULL: &str = "This board has too many answers. Tell the sender what you think.";
const TRIES_PER_ADDRESS: u32 = 60;
const MAX_ANSWERS: usize = 1000;

#[derive(Deserialize, utoipa::ToSchema)]
pub struct LikeDraft {
    pub bookmark_id: Uuid,
    pub visitor_id: Uuid,
    pub is_liked: bool,
}

add_body_rules! {
    LikeDraft => object().field("bookmark_id", build_uuid_rule()).field("visitor_id", build_uuid_rule()).field("is_liked", boolean());
}

async fn find_answer_folder(
    state: &AppState,
    headers: &HeaderMap,
    token: &str,
) -> ApiResult<Folder> {
    let boards = &state.marketing.boards;
    let key = format!("answer:{}", find_address(headers));
    if !boards.tries.try_take(&key, TRIES_PER_ADDRESS) {
        return Err(DomainError::TooManyTries.into());
    }
    let folder = find_open_folder(state, token).await?;
    if boards.answers.list_answers(folder.id).await?.len() >= MAX_ANSWERS {
        return Err(DomainError::QuotaExceeded(BOARD_FULL.to_string()).into());
    }
    Ok(folder)
}

async fn validate_item(state: &AppState, folder: &Folder, id: Uuid) -> ApiResult<()> {
    let bookmarks = &state.marketing.boards.bookmarks;
    let rows = bookmarks.list_bookmarks(folder).await?;
    if rows.iter().any(|row| row.id == id) {
        return Ok(());
    }
    Err(DomainError::NotFound("This idea is not on the board any more.".to_string()).into())
}

#[utoipa::path(post, path = "/api/v1/shared/{token}/likes", tag = "Folders",
    params(("token" = String, Path, description = "The secret part of the link")),
    request_body = LikeDraft,
    responses((status = 204, description = "Saved"), (status = 404, description = "Not found")))]
pub async fn save_like(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(token): Path<String>,
    ValidJson(draft): ValidJson<LikeDraft>,
) -> ApiResult<StatusCode> {
    let folder = find_answer_folder(&state, &headers, &token).await?;
    validate_item(&state, &folder, draft.bookmark_id).await?;
    let answers = &state.marketing.boards.answers;
    if !draft.is_liked {
        answers
            .delete_like(draft.bookmark_id, draft.visitor_id)
            .await?;
        return Ok(StatusCode::NO_CONTENT);
    }
    let like = AnswerDraft {
        folder_id: folder.id,
        bookmark_id: draft.bookmark_id,
        visitor_id: draft.visitor_id,
        kind: AnswerKind::Like,
        name: None,
        text: None,
    };
    answers.save_answer(&like).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path = "/api/v1/shared/{token}/comments", tag = "Folders",
    params(("token" = String, Path, description = "The secret part of the link")),
    request_body = CommentDraft,
    responses((status = 204, description = "Saved"), (status = 400, description = "Bad text"),
               (status = 404, description = "Not found")))]
pub async fn save_comment(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(token): Path<String>,
    ValidJson(draft): ValidJson<CommentDraft>,
) -> ApiResult<StatusCode> {
    let draft = validate_comment(&draft)?;
    let folder = find_answer_folder(&state, &headers, &token).await?;
    validate_item(&state, &folder, draft.bookmark_id).await?;
    let comment = AnswerDraft {
        folder_id: folder.id,
        bookmark_id: draft.bookmark_id,
        visitor_id: draft.visitor_id,
        kind: AnswerKind::Comment,
        name: Some(draft.name).filter(|name| !name.is_empty()),
        text: Some(draft.text),
    };
    state.marketing.boards.answers.save_answer(&comment).await?;
    Ok(StatusCode::NO_CONTENT)
}
