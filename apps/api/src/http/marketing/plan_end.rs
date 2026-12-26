use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use chrono::Utc;
use kilat_core::domain::bookmark::BookmarkKind;
use kilat_core::domain::credit::{CreditPeriod, PlanKind};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::shop::ShopReader;
use serde::Serialize;
use uuid::Uuid;

use super::credits::{find_credits, CreditSetup, PLANS_CLOSED};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const ADS_CLOSED: &str = "A plan opens the ads again. Your posts and saved ads are still here.";
const VIDEOS_CLOSED: &str = "A plan makes new videos again. Your scenes are still here.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PlanEnd {
    New,
    Seen,
}

fn build_seen_key(period_id: Uuid) -> String {
    format!("trial-end:{period_id}")
}

async fn find_over_period(
    credits: &CreditSetup,
    workspace_id: Uuid,
) -> Result<Option<CreditPeriod>, DomainError> {
    let period = credits.repository.find_period(workspace_id).await?;
    Ok(period.filter(|period| period.is_over(Utc::now())))
}

pub async fn find_plan_end(
    state: &AppState,
    workspace_id: Uuid,
) -> Result<Option<PlanEnd>, DomainError> {
    let Some(credits) = &state.marketing.credits else {
        return Ok(None);
    };
    let now = Utc::now();
    let first = credits.rules.build_trial(now);
    let period = credits.repository.load_period(workspace_id, &first).await?;
    if !period.is_over(now) {
        return Ok(None);
    }
    if period.plan != PlanKind::Trial || credits.billing.is_none() {
        return Ok(Some(PlanEnd::Seen));
    }
    let slots = &state.marketing.brand_state.searches;
    let is_seen = slots.count_slots(&build_seen_key(period.id)).await? > 0;
    Ok(Some(if is_seen { PlanEnd::Seen } else { PlanEnd::New }))
}

pub async fn has_open_ads(state: &AppState, member: &WorkspaceMember) -> Result<bool, DomainError> {
    if !member.has_plan {
        return Ok(true);
    }
    has_workspace_ads(state, member.workspace_id).await
}

pub async fn has_workspace_ads(state: &AppState, workspace_id: Uuid) -> Result<bool, DomainError> {
    let credits = state.marketing.credits.as_ref();
    let credits = credits.filter(|credits| !credits.has_ads_after);
    let Some(credits) = credits.filter(|_| state.accounts.catalog_id != Some(workspace_id)) else {
        return Ok(true);
    };
    let over = find_over_period(credits, workspace_id).await?;
    Ok(over.is_none())
}

pub async fn validate_open_ads(
    state: &AppState,
    member: &WorkspaceMember,
) -> Result<(), DomainError> {
    if has_open_ads(state, member).await? {
        return Ok(());
    }
    Err(DomainError::QuotaExceeded(ADS_CLOSED.to_string()))
}

pub async fn validate_open_plan(
    state: &AppState,
    member: &WorkspaceMember,
) -> Result<(), DomainError> {
    let Some(credits) = find_credits(state, member) else {
        return Ok(());
    };
    match find_over_period(credits, member.workspace_id).await? {
        None => Ok(()),
        Some(_) => Err(DomainError::QuotaExceeded(VIDEOS_CLOSED.to_string())),
    }
}

pub async fn find_follow_limit(
    state: &AppState,
    reader: ShopReader,
) -> Result<Option<(PlanKind, i64)>, DomainError> {
    let Some(credits) = &state.marketing.credits else {
        return Ok(None);
    };
    let period = credits.repository.find_period(reader.workspace_id).await?;
    let mut plan = period.map_or(PlanKind::Trial, |period| period.plan);
    let Some(billing) = &credits.billing else {
        return Ok(Some((plan, credits.trial_shops)));
    };
    if plan == PlanKind::Trial {
        let open = billing.load_open(reader.workspace_id).await?;
        plan = open.map_or(plan, |row| row.plan);
    }
    let offer = billing.prices.get_offer(plan);
    let limit = offer.map_or(credits.trial_shops, |offer| offer.shops);
    Ok(Some((plan, limit)))
}

async fn is_own_ad(
    state: &AppState,
    (member, id): (&WorkspaceMember, Uuid),
) -> Result<bool, DomainError> {
    let boards = &state.marketing.boards;
    let saved = boards.bookmarks.list_saved(member.workspace_id).await?;
    let mut rows = saved.iter();
    if rows.any(|row| row.kind == BookmarkKind::Ad && row.target_id == id) {
        return Ok(true);
    }
    let added = boards.added.find_added(member.workspace_id, id).await?;
    Ok(added.is_some())
}

pub async fn validate_ad_access(
    state: &AppState,
    (member, id): (&WorkspaceMember, Uuid),
) -> Result<(), DomainError> {
    let access = validate_open_ads(state, member).await;
    if access.is_err() && is_own_ad(state, (member, id)).await? {
        return Ok(());
    }
    access
}

#[utoipa::path(post, path = "/api/v1/credits/trial-end", tag = "Plans", security(("api_key" = [])),
    responses((status = 204, description = "The person saw the page about the end of the trial")))]
pub async fn save_trial_end(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<StatusCode> {
    let credits = find_credits(&state, &member);
    let credits = credits.ok_or_else(|| DomainError::NotFound(PLANS_CLOSED.to_string()))?;
    if let Some(period) = find_over_period(credits, member.workspace_id).await? {
        let slots = &state.marketing.brand_state.searches;
        slots.try_take_slot(&build_seen_key(period.id), 1).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}
