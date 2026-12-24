use std::sync::Arc;

use axum::extract::{FromRequestParts, Query, State};
use axum::http::request::Parts;
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use kilat_core::application::billing_move::PlanMove;
use kilat_core::application::billing_service::BillingService;
use kilat_core::domain::billing::{BillingPage, CheckoutRequest, Invoice};
use kilat_core::domain::credit::PlanKind;
use kilat_core::domain::error::DomainError;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::credits::{find_credits, CreditSetup};
use crate::http::access::{load_signed_in, WorkspaceMember};
use crate::http::error::{ApiError, ApiResult};
use crate::http::AppState;

const PAYMENT_CLOSED: &str = "You cannot pay yet. Your trial and your work stay the same.";
const SIGNATURE_HEADER: &str = "stripe-signature";
const PLAN_PAGE: &str = "settings/credits";

#[derive(Deserialize, utoipa::ToSchema, utoipa::IntoParams)]
pub struct PlanChoice {
    pub plan: PlanKind,
    #[serde(default)]
    pub is_today: bool,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct EndingRequest {
    pub is_ending: bool,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct PageRequest {
    pub page: BillingPage,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct PageLink {
    pub url: String,
}

pub struct Payer {
    workspace_id: Uuid,
    email: String,
}

impl FromRequestParts<Arc<AppState>> for Payer {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        let signed_in = load_signed_in(&parts.headers, state).await?;
        let member = WorkspaceMember::from_request_parts(parts, state).await?;
        Ok(Self {
            workspace_id: member.workspace_id,
            email: signed_in.person.email,
        })
    }
}

fn build_closed() -> DomainError {
    DomainError::NotConfigured(PAYMENT_CLOSED.to_string())
}

fn get_credits(state: &AppState) -> Result<&CreditSetup, DomainError> {
    state.marketing.credits.as_ref().ok_or_else(build_closed)
}

fn get_service(state: &AppState) -> Result<&BillingService, DomainError> {
    let billing = get_credits(state)?.billing.as_deref();
    billing.ok_or_else(build_closed)
}

fn build_page_link(credits: &CreditSetup, query: &str) -> String {
    let site = credits.site_url.trim_end_matches('/');
    format!("{site}/{PLAN_PAGE}{query}")
}

#[utoipa::path(post, path = "/api/v1/credits/checkout", tag = "Plans", request_body = PlanChoice,
    responses((status = 200, body = PageLink), (status = 503, description = "Nobody can pay yet")))]
pub async fn create_checkout(
    member: WorkspaceMember,
    payer: Payer,
    State(state): State<Arc<AppState>>,
    Json(choice): Json<PlanChoice>,
) -> ApiResult<Json<PageLink>> {
    let credits = find_credits(&state, &member).ok_or_else(build_closed)?;
    let period = credits.load_book(payer.workspace_id).await?.period;
    let has_free_days = !period.is_paid() && !choice.is_today;
    let request = CheckoutRequest {
        workspace_id: payer.workspace_id,
        plan: choice.plan,
        email: payer.email,
        customer_id: None,
        trial_ends_at: has_free_days.then_some(period.ends_at),
        done_url: build_page_link(credits, "/done"),
        back_url: build_page_link(credits, "/plans"),
    };
    let url = get_service(&state)?.start_checkout(request).await?;
    Ok(Json(PageLink { url }))
}

#[utoipa::path(get, path = "/api/v1/credits/move", tag = "Plans", params(PlanChoice),
    responses((status = 200, body = PlanMove)))]
pub async fn get_move(
    payer: Payer,
    State(state): State<Arc<AppState>>,
    Query(choice): Query<PlanChoice>,
) -> ApiResult<Json<PlanMove>> {
    let service = get_service(&state)?;
    let found = service.load_move(payer.workspace_id, (choice.plan, choice.is_today));
    let found = found.await?;
    Ok(Json(found))
}

#[utoipa::path(post, path = "/api/v1/credits/move", tag = "Plans", request_body = PlanMove,
    responses((status = 204), (status = 402, description = "The bank refused the card")))]
pub async fn save_move(
    payer: Payer,
    State(state): State<Arc<AppState>>,
    Json(wanted): Json<PlanMove>,
) -> ApiResult<StatusCode> {
    let service = get_service(&state)?;
    service.start_move(payer.workspace_id, &wanted).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(put, path = "/api/v1/credits/ending", tag = "Plans", request_body = EndingRequest,
    responses((status = 204)))]
pub async fn save_ending(
    payer: Payer,
    State(state): State<Arc<AppState>>,
    Json(request): Json<EndingRequest>,
) -> ApiResult<StatusCode> {
    let service = get_service(&state)?;
    let is_ending = request.is_ending;
    service.set_ending(payer.workspace_id, is_ending).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(get, path = "/api/v1/credits/invoices", tag = "Plans",
    responses((status = 200, body = Vec<Invoice>)))]
pub async fn list_invoices(
    payer: Payer,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<Vec<Invoice>>> {
    let service = get_service(&state)?;
    let known = service.subscriptions.find_subscription(payer.workspace_id);
    let Some(known) = known.await? else {
        return Ok(Json(Vec::new()));
    };
    let invoices = service.provider.list_invoices(&known.customer_id).await?;
    Ok(Json(invoices))
}

#[utoipa::path(post, path = "/api/v1/credits/pages", tag = "Plans", request_body = PageRequest,
    responses((status = 200, body = PageLink)))]
pub async fn open_page(
    payer: Payer,
    State(state): State<Arc<AppState>>,
    Json(request): Json<PageRequest>,
) -> ApiResult<Json<PageLink>> {
    let service = get_service(&state)?;
    let current = service.get_open(payer.workspace_id).await?;
    let back = build_page_link(get_credits(&state)?, "");
    let page = (request.page, back.as_str());
    let url = service.provider.open_page(&current.customer_id, page);
    Ok(Json(PageLink { url: url.await? }))
}

#[utoipa::path(post, path = "/api/v1/billing/events", tag = "Plans", request_body = String,
    responses((status = 200), (status = 401, description = "The signature is not correct")))]
pub async fn save_event(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: String,
) -> ApiResult<StatusCode> {
    let signature = headers.get(SIGNATURE_HEADER);
    let signature = signature.and_then(|value| value.to_str().ok());
    let service = get_service(&state)?;
    service.save_event(&body, signature.unwrap_or("")).await?;
    Ok(StatusCode::OK)
}
