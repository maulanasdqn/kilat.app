use std::sync::Arc;

use axum::extract::State;
use axum::http::header::SET_COOKIE;
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use kilat_core::application::account_service::OpenSession;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::left_account::LeftAccount;
use kilat_core::domain::removed_brand::format_last_day;
use serde::Serialize;
use uuid::Uuid;

use super::access::load_signed_in;
use super::brand_room::OpenBrand;
use super::error::ApiResult;
use super::leaving::count_posts;
use super::marketing::credits::OpenFeatures;
use super::person_answer::{build_person, PersonResponse};
use super::session_cookie::{build_session_cookie, find_session_token};
use super::AppState;

const MISSING: &str = "kilat cannot bring this account back.";
const DAY: &str = "%B %-d";

#[derive(Serialize, utoipa::ToSchema)]
pub struct LeftView {
    pub left_on: String,
    pub last_day: String,
    pub name: Option<String>,
    pub color: Option<String>,
    pub brands: usize,
    pub posts: usize,
    pub paid_until: Option<String>,
}

pub fn build_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/account/left", get(get_left))
        .route("/account/left/restore", post(restore_account))
}

pub fn build_left_answer(opened: &OpenSession) -> Option<Response> {
    let left_at = opened.person.left_at?;
    let body = PersonResponse {
        email: opened.person.email.clone(),
        is_confirmed: opened.person.is_confirmed(),
        is_team: false,
        has_new_brand: false,
        left_until: Some(format_last_day(left_at)),
        features: OpenFeatures::default(),
        brand: OpenBrand::default(),
    };
    let cookie = build_session_cookie(&opened.token);
    Some(([(SET_COOKIE, cookie)], Json(body)).into_response())
}

async fn load_left(state: &AppState, headers: &HeaderMap) -> Result<LeftAccount, DomainError> {
    let token = find_session_token(headers).ok_or(DomainError::Unauthorized)?;
    let found = state.accounts.service.find_left(&token).await?;
    found.ok_or(DomainError::Unauthorized)
}

async fn find_paid_day(
    state: &AppState,
    brand_id: Uuid,
    now: DateTime<Utc>,
) -> Result<Option<String>, DomainError> {
    let Some(credits) = &state.marketing.credits else {
        return Ok(None);
    };
    let period = credits.repository.find_period(brand_id).await?;
    let paid = period.filter(|period| period.is_paid() && period.ends_at > now);
    Ok(paid.map(|period| period.ends_at.format(DAY).to_string()))
}

#[utoipa::path(get, path = "/api/v1/account/left", tag = "Account",
    responses((status = 200, body = LeftView, description = "The account that the person deleted"),
              (status = 401, description = "No deleted account for this session")))]
pub async fn get_left(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> ApiResult<Json<LeftView>> {
    let left = load_left(&state, &headers).await?;
    let (posts, _) = count_posts(&state, &left.brand_ids).await?;
    let mut view = LeftView {
        left_on: left.left_at.format(DAY).to_string(),
        last_day: format_last_day(left.left_at),
        name: None,
        color: None,
        brands: left.brand_ids.len(),
        posts,
        paid_until: None,
    };
    if let Some(first) = left.brand_ids.first() {
        let brand = state.marketing.brands.find_brand(*first).await?.details;
        view.name = Some(brand.name).filter(|name| !name.is_empty());
        view.color = brand.colors.into_iter().next();
        view.paid_until = find_paid_day(&state, *first, Utc::now()).await?;
    }
    Ok(Json(view))
}

#[utoipa::path(post, path = "/api/v1/account/left/restore", tag = "Account",
    responses((status = 200, body = PersonResponse, description = "The account is back, with no plan"),
              (status = 404, description = "kilat cannot bring the account back")))]
pub async fn restore_account(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> ApiResult<Json<PersonResponse>> {
    let left = load_left(&state, &headers).await?;
    let service = &state.accounts.service;
    if !service.restore_account(left.person_id).await? {
        return Err(DomainError::NotFound(MISSING.to_string()).into());
    }
    let signed_in = load_signed_in(&headers, &state).await?;
    Ok(Json(build_person(&state, &signed_in).await))
}
