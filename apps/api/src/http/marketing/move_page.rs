use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use chrono::Utc;
use kilat_core::domain::account::{MemberRole, SignedIn};
use kilat_core::domain::credit::PlanKind;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::move_sheet::MoveSheet;
use kilat_core::domain::old_account::MoveNumbers;
use kilat_core::domain::post::Post;
use serde::Serialize;
use uuid::Uuid;

use super::posts::{build_view, PostView};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const MISSING_MOVE: &str = "This workspace did not move from Zonehook.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MoveVisit {
    New,
    Seen,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct MoveView {
    pub before: MoveNumbers,
    pub after: MoveNumbers,
    pub undated_drafts: i64,
    pub undated_draft: Option<Uuid>,
    pub has_new_way: bool,
    pub has_bill: bool,
    pub next_post: Option<PostView>,
    pub support_email: Option<String>,
}

pub async fn find_move_visit(state: &AppState, signed_in: &SignedIn) -> Option<MoveVisit> {
    let sheet = state.accounts.moves.find_sheet(signed_in.tenant.id).await;
    let sheet = sheet.unwrap_or_else(|error| {
        tracing::warn!(%error, "The numbers of a move were not read.");
        None
    });
    let sheet = sheet.filter(|sheet| sheet.after.is_some())?;
    Some(if sheet.is_new(signed_in.person.id) {
        MoveVisit::New
    } else {
        MoveVisit::Seen
    })
}

async fn find_sheet(
    state: &AppState,
    workspace_id: Uuid,
) -> Result<(MoveSheet, MoveNumbers), DomainError> {
    let sheet = state.accounts.moves.find_sheet(workspace_id).await?;
    let found = sheet.and_then(|sheet| sheet.after.map(|after| (sheet, after)));
    found.ok_or_else(|| DomainError::NotFound(MISSING_MOVE.to_string()))
}

async fn has_old_trial(state: &AppState, workspace_id: Uuid) -> Result<bool, DomainError> {
    let Some(credits) = &state.marketing.credits else {
        return Ok(false);
    };
    let period = credits.repository.find_period(workspace_id).await?;
    let now = Utc::now();
    Ok(period.is_some_and(|period| period.plan == PlanKind::Trial && period.ends_at <= now))
}

async fn find_next_post(
    state: &AppState,
    workspace_id: Uuid,
) -> Result<Option<PostView>, DomainError> {
    let Some(service) = &state.marketing.posts.service else {
        return Ok(None);
    };
    let now = Utc::now();
    let find_time = |post: &Post| post.plan.as_ref().map(|plan| plan.goes_out_at);
    let rows = service.posts.list_planned(workspace_id).await?;
    let coming = rows
        .into_iter()
        .filter(|post| find_time(post).is_some_and(|time| time > now));
    let next = coming.min_by_key(find_time);
    Ok(next.map(|post| build_view(state, post)))
}

#[utoipa::path(get, path = "/api/v1/move", tag = "Plans", security(("api_key" = [])),
    responses((status = 200, body = MoveView, description = "The numbers before and after the move from Zonehook"),
              (status = 404, description = "This workspace did not move")))]
pub async fn read_move(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<MoveView>> {
    let (mut sheet, mut after) = find_sheet(&state, member.workspace_id).await?;
    if has_old_trial(&state, member.workspace_id).await? {
        sheet.before.credits = 0;
        after.credits = 0;
    }
    let is_owner = member.role == MemberRole::Owner;
    Ok(Json(MoveView {
        before: sheet.before,
        after,
        undated_drafts: sheet.waiting.undated_drafts,
        undated_draft: sheet.waiting.undated_draft,
        has_new_way: sheet.waiting.own_channels > 0,
        has_bill: is_owner && sheet.before.plans > 0,
        next_post: find_next_post(&state, member.workspace_id).await?,
        support_email: state.accounts.support_email.clone(),
    }))
}

#[utoipa::path(post, path = "/api/v1/move/seen", tag = "Plans", security(("api_key" = [])),
    responses((status = 204, description = "The person saw the page about the move")))]
pub async fn save_move_seen(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<StatusCode> {
    if let Some(person_id) = member.person_id {
        let moves = &state.accounts.moves;
        moves.save_seen(member.workspace_id, person_id).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}
