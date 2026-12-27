use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post_batch::{BatchRow, PostBatch};
use serde::Serialize;

use super::start_batch_work;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::marketing::idea_wait::load_idea_wait;
use crate::http::marketing::post_allowance::Allowance;
use crate::http::marketing::post_batches::STILL_WRITING;
use crate::http::marketing::post_setup::load_allowance;
use crate::http::marketing::write_stop::WriteStop;
use crate::http::AppState;

const FEW_CREDITS: &str = "You have no credits for a post now.";

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct BatchWait {
    pub count: usize,
    pub open: usize,
    pub post_credits: i64,
    pub brands: usize,
    pub stop: Option<WriteStop>,
    pub opens_at: Option<DateTime<Utc>>,
    pub has_open_bill: bool,
    pub can_add: bool,
    pub owner: Option<String>,
}

pub fn has_few_credits(allowance: &Allowance) -> bool {
    let stop = allowance.credits.as_ref().and_then(|line| line.stop);
    stop.is_some_and(|stop| stop != WriteStop::Email)
}

fn count_open(allowance: &Allowance) -> usize {
    usize::try_from(allowance.count_open_posts()).unwrap_or_default()
}

pub async fn is_credit_stop(state: &AppState, member: &WorkspaceMember) -> bool {
    let allowance = load_allowance(state, member).await;
    allowance.is_ok_and(|allowance| has_few_credits(&allowance))
}

async fn find_owner_email(
    state: &AppState,
    member: &WorkspaceMember,
) -> Result<Option<String>, DomainError> {
    if member.validate_owner().is_ok() {
        return Ok(None);
    }
    let owners = state
        .accounts
        .mails
        .list_owners(member.workspace_id)
        .await?;
    let is_owner = owners
        .iter()
        .any(|owner| Some(owner.id) == member.person_id);
    let first = owners.into_iter().next().filter(|_| !is_owner);
    Ok(first.map(|owner| owner.email))
}

pub async fn load_batch_wait(
    state: &AppState,
    member: &WorkspaceMember,
    count: usize,
) -> Result<Option<BatchWait>, DomainError> {
    let allowance = load_allowance(state, member).await?;
    let Some(credits) = allowance.credits.as_ref().filter(|_| count > 0) else {
        return Ok(None);
    };
    let wait = load_idea_wait(state, member, &allowance).await?;
    let brands = state
        .accounts
        .brands
        .list_account_brands(member.workspace_id);
    let can_add = wait.can_add();
    let owner = find_owner_email(state, member).await?;
    Ok(Some(BatchWait {
        count,
        open: count_open(&allowance).min(count),
        post_credits: credits.post,
        brands: brands.await?.len(),
        stop: wait.stop,
        opens_at: wait.opens_at,
        has_open_bill: wait.has_open_bill,
        can_add,
        owner: owner.filter(|_| can_add),
    }))
}

fn list_waiting(batch: PostBatch, open: usize) -> Vec<(usize, BatchRow)> {
    let rows = batch.rows.into_iter().enumerate();
    rows.filter(|(_, row)| row.needs_credits)
        .take(open)
        .collect()
}

#[utoipa::path(post, path = "/api/v1/plan/writing/waiting", tag = "Posts",
    security(("api_key" = [])),
    responses((status = 202, description = "kilat writes the posts that waited for credits"),
              (status = 402, description = "The credits are still too low"),
              (status = 409, description = "kilat writes the other posts now")))]
pub async fn start_waiting_rows(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<StatusCode> {
    let posts = &state.marketing.posts.find_service()?.posts;
    let Some(batch) = posts.find_batch(member.workspace_id).await? else {
        return Ok(StatusCode::ACCEPTED);
    };
    if batch.count_waiting() == 0 {
        return Ok(StatusCode::ACCEPTED);
    }
    let rows = list_waiting(batch, count_open(&load_allowance(&state, &member).await?));
    if rows.is_empty() {
        return Err(DomainError::QuotaExceeded(FEW_CREDITS.to_string()).into());
    }
    if !posts.open_batch(member.workspace_id, Utc::now()).await? {
        return Err(DomainError::AlreadyExists(STILL_WRITING.to_string()).into());
    }
    start_batch_work(&state, member, rows);
    Ok(StatusCode::ACCEPTED)
}
