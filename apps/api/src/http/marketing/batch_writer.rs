use std::sync::Arc;

use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_batch::{BatchIdea, BatchRow, PostBatch};
use kilat_core::domain::post_failure::WRITE_FAILED;
use uuid::Uuid;

use self::batch_letter::{list_ready_posts, send_batch_mail};
use self::batch_wait::is_credit_stop;
use super::post_checks::find_own_post;
use super::post_create::post_writing::{take_work_uses, write_whole_post, WorkUses};
use super::post_create::{start_post, PostRequest};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

#[path = "batch_letter.rs"]
mod batch_letter;
#[path = "batch_wait.rs"]
pub mod batch_wait;

fn build_request(idea: &BatchIdea) -> PostRequest {
    PostRequest {
        ad_id: idea.ad_id,
        idea: idea.idea.clone(),
        theme: idea.theme.clone(),
        like_id: idea.like_id,
        opening: idea.opening,
        product_id: idea.product_id,
        image_key: idea.image_key.clone(),
        question_id: idea.question_id,
        angle: idea.angle,
        has_cards: idea.has_cards,
        ..PostRequest::default()
    }
}

async fn start_old_post(
    state: &AppState,
    member: &WorkspaceMember,
    id: Uuid,
) -> ApiResult<(Post, WorkUses)> {
    let post = find_own_post(state, member, id).await?;
    let uses = take_work_uses(state, member, (false, post.must_get_cards())).await?;
    let service = state.marketing.posts.find_service()?;
    Ok((service.start_write(post, 0).await?, uses))
}

fn find_problem(error: DomainError) -> String {
    match error {
        DomainError::QuotaExceeded(text)
        | DomainError::InvalidInput(text)
        | DomainError::NotFound(text) => text,
        error => {
            tracing::error!(%error, "A post of a week did not start.");
            WRITE_FAILED.to_string()
        }
    }
}

async fn build_failed_row(
    state: &AppState,
    member: &WorkspaceMember,
    (row, error): (&BatchRow, DomainError),
) -> BatchRow {
    let is_quota = matches!(error, DomainError::QuotaExceeded(_));
    let has_cards = row.idea.has_cards;
    BatchRow {
        needs_credits: is_quota && is_credit_stop(state, (member, has_cards)).await,
        problem: Some(find_problem(error)),
        ..row.clone()
    }
}

async fn write_row(
    state: &AppState,
    member: &WorkspaceMember,
    (place, row): (usize, &BatchRow),
) -> Result<(), DomainError> {
    let posts = &state.marketing.posts.find_service()?.posts;
    let started = match row.post_id {
        Some(id) => start_old_post(state, member, id).await,
        None => start_post(state, member, &build_request(&row.idea)).await,
    };
    let (post, uses) = match started {
        Ok(started) => started,
        Err(error) => {
            let row = build_failed_row(state, member, (row, error.0)).await;
            return posts
                .save_batch_row(member.workspace_id, (place, &row))
                .await;
        }
    };
    let row = BatchRow {
        post_id: Some(post.id),
        problem: None,
        needs_credits: false,
        ..row.clone()
    };
    posts
        .save_batch_row(member.workspace_id, (place, &row))
        .await?;
    Box::pin(write_whole_post(
        state,
        member.build_reader()?,
        (post, None, uses),
    ))
    .await;
    Ok(())
}

async fn save_short_rows(
    state: &AppState,
    member: &WorkspaceMember,
    batch: &mut PostBatch,
) -> Result<(), DomainError> {
    let ready = list_ready_posts(state, batch).await?;
    let is_ready = |row: &BatchRow| ready.iter().any(|post| Some(post.id) == row.post_id);
    if ready.len() == batch.rows.len() || !is_credit_stop(state, (member, false)).await {
        return Ok(());
    }
    let posts = &state.marketing.posts.find_service()?.posts;
    for (place, row) in batch.rows.iter_mut().enumerate() {
        if !row.needs_credits && !is_ready(row) {
            row.needs_credits = true;
            let turn = (place, &*row);
            posts.save_batch_row(member.workspace_id, turn).await?;
        }
    }
    Ok(())
}

async fn save_real_end(state: &AppState, member: &WorkspaceMember) -> Result<(), DomainError> {
    let workspace_id = member.workspace_id;
    let posts = &state.marketing.posts.find_service()?.posts;
    let Some(mut batch) = posts.find_batch(workspace_id).await? else {
        return Ok(());
    };
    save_short_rows(state, member, &mut batch).await?;
    let ready = list_ready_posts(state, &batch).await?;
    let weekly = posts.find_weekly(workspace_id).await?;
    let last = weekly.and_then(|weekly| weekly.last);
    match batch.build_end(ready.len()) {
        Some(end) if last.is_some_and(|last| last.monday == end.monday) => {
            posts.save_weekly_end(workspace_id, end).await
        }
        _ => Ok(()),
    }
}

async fn write_batch(state: &AppState, member: &WorkspaceMember, rows: Vec<(usize, BatchRow)>) {
    for (place, row) in &rows {
        if let Err(error) = Box::pin(write_row(state, member, (*place, row))).await {
            tracing::error!(%error, "A post of a week was not written.");
        }
    }
    let Ok(service) = state.marketing.posts.find_service() else {
        return;
    };
    if let Err(error) = save_real_end(state, member).await {
        tracing::error!(%error, "The end of a week was not saved.");
    }
    if let Err(error) = service.posts.close_batch(member.workspace_id).await {
        tracing::error!(%error, "The posts of a week did not close.");
    }
    if let Err(error) = send_batch_mail(state, member).await {
        tracing::error!(%error, "An email about a week was not sent.");
    }
}

pub fn start_batch_work(
    state: &Arc<AppState>,
    member: WorkspaceMember,
    rows: Vec<(usize, BatchRow)>,
) {
    let state = state.clone();
    tokio::spawn(async move { Box::pin(write_batch(&state, &member, rows)).await });
}
