use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::State;
use axum::http::header::SET_COOKIE;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use chrono::Utc;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post_list::PostSearch;
use kilat_core::domain::removed_brand::format_last_day;
use serde::Serialize;
use uuid::Uuid;

use super::access::load_signed_in;
use super::account_requests::PasswordRequest;
use super::error::ApiResult;
use super::marketing::billing::get_service;
use super::session_cookie::build_empty_cookie;
use super::AppState;

const PLAN_STAYS: &str = "The plan did not stop, so the account stays.";

#[derive(Serialize, utoipa::ToSchema)]
pub struct LeavingView {
    pub last_day: String,
    pub brands: usize,
    pub posts: usize,
    pub planned: usize,
    pub other_people: i64,
    pub plan: Option<LeavingPlan>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct LeavingPlan {
    pub days_left: i64,
    pub is_ending: bool,
}

pub fn build_routes() -> Router<Arc<AppState>> {
    Router::new().route("/account/leaving", get(get_leaving).post(hide_account))
}

pub async fn count_posts(
    state: &AppState,
    brand_ids: &[Uuid],
) -> Result<(usize, usize), DomainError> {
    let Some(service) = &state.marketing.posts.service else {
        return Ok((0, 0));
    };
    let (now, mut posts, mut planned) = (Utc::now(), 0, 0);
    for id in brand_ids {
        let search = PostSearch::parse("");
        let counts = service.posts.count_groups(*id, &search).await?;
        posts += counts.count_all();
        let rows = service.posts.list_planned(*id).await?;
        let plans = rows.iter().filter_map(|post| post.plan.as_ref());
        planned += plans.filter(|plan| plan.goes_out_at > now).count();
    }
    Ok((posts, planned))
}

async fn find_plan(
    state: &AppState,
    account_ids: &[Uuid],
) -> Result<Option<LeavingPlan>, DomainError> {
    let Ok(service) = get_service(state) else {
        return Ok(None);
    };
    for id in account_ids {
        if let Some(open) = service.load_open(*id).await? {
            let left = (open.ends_at - Utc::now()).num_hours();
            return Ok(Some(LeavingPlan {
                days_left: (left.max(0) + 23) / 24,
                is_ending: open.is_ending,
            }));
        }
    }
    Ok(None)
}

#[utoipa::path(get, path = "/api/v1/account/leaving", tag = "Account",
    responses((status = 200, body = LeavingView, description = "What stops when the person deletes the account")))]
pub async fn get_leaving(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> ApiResult<Json<LeavingView>> {
    let person = load_signed_in(&headers, &state).await?.person;
    let leaving = state.accounts.service.load_leaving(person.id).await?;
    let (posts, planned) = count_posts(&state, &leaving.brand_ids).await?;
    Ok(Json(LeavingView {
        last_day: format_last_day(Utc::now()),
        brands: leaving.brand_ids.len(),
        posts,
        planned,
        other_people: leaving.other_people,
        plan: find_plan(&state, &leaving.account_ids).await?,
    }))
}

async fn stop_plans(state: &AppState, account_ids: &[Uuid]) -> Result<(), DomainError> {
    let Ok(service) = get_service(state) else {
        return Ok(());
    };
    for id in account_ids {
        if let Err(error) = service.stop_all_plans(*id).await {
            tracing::error!(%error, account_id = %id, "The plan of a leaving account did not stop.");
            return Err(DomainError::PaymentSilent(PLAN_STAYS.to_string()));
        }
    }
    Ok(())
}

#[utoipa::path(post, path = "/api/v1/account/leaving", tag = "Account", request_body = PasswordRequest,
    responses((status = 204, description = "Stopped the plan, and hid the account"),
              (status = 400, description = "Wrong password"),
              (status = 502, description = "The plan did not stop. The account stays")))]
pub async fn hide_account(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    ValidJson(body): ValidJson<PasswordRequest>,
) -> ApiResult<Response> {
    let person = load_signed_in(&headers, &state).await?.person;
    state.accounts.take_try(&headers, &person.email)?;
    let service = &state.accounts.service;
    service.validate_owner(&person, &body.password).await?;
    let leaving = service.load_leaving(person.id).await?;
    stop_plans(&state, &leaving.account_ids).await?;
    if let Some(discord) = &state.accounts.discord {
        discord.requests.delete_user(person.id).await?;
    }
    service.hide_account(&person, Utc::now()).await?;
    Ok((StatusCode::NO_CONTENT, [(SET_COOKIE, build_empty_cookie())]).into_response())
}
