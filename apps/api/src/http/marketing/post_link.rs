use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use chrono::Utc;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post_plan::OwnedPost;
use uuid::Uuid;

use super::due_letters::load_due_letter;
use super::posts::find_open_post;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const MAX_MAILS: u32 = 5;
const CLOSED_MAIL: &str =
    "kilat cannot send you this email. Look at your email choices in Settings.";
const MISSING_PLAN: &str = "This post has no plan. Choose where to post first.";

#[utoipa::path(post, path = "/api/v1/posts/{id}/mail", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 204, description = "The email with the link is on its way"),
              (status = 400, description = "The post has no plan, or the person gets no emails"),
              (status = 429, description = "Too many emails")))]
pub async fn send_post_link(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    let post = find_open_post(&state, &member, id).await?;
    post.validate_yes()?;
    let owned = OwnedPost {
        workspace_id: member.workspace_id,
        post,
    };
    let person_id = member.person_id.filter(|_| state.accounts.has_mail);
    let letter = match person_id {
        Some(person_id) => load_due_letter(&state, &owned, person_id).await?,
        None => None,
    };
    let letter = letter.ok_or_else(|| DomainError::InvalidInput(CLOSED_MAIL.to_string()))?;
    let mail = letter.build_due_mail(&owned.post, Utc::now());
    let mail = mail.ok_or_else(|| DomainError::InvalidInput(MISSING_PLAN.to_string()))?;
    let key = format!("post-link:{}", mail.to);
    if !state.accounts.tries.try_take(&key, MAX_MAILS) {
        return Err(DomainError::TooManyTries.into());
    }
    state.accounts.service.send_mail(&mail).await?;
    Ok(StatusCode::NO_CONTENT)
}
