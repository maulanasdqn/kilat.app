use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::get;
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use kilat_core::application::billing_service::BillingService;
use kilat_core::domain::account::{MemberRole, SignedIn};
use kilat_core::domain::brand_wait::{
    build_waits, find_choice_start, find_month_start, BrandTurn, WaitRules,
};
use kilat_core::domain::credit::PlanKind;
use kilat_core::domain::error::DomainError;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::access::load_signed_in;
use super::error::ApiResult;
use super::own_brands::MISSING_BRAND;
use super::AppState;
use crate::add_body_rules;
use crate::http::body_rules::build_uuid_rule;
use zod_rs::prelude::*;

const MISSING_CHOICE: &str =
    "You do not choose a brand now. Your plan has a place for each open brand.";
const OWNER_ONLY: &str = "Only the owner of the account can choose the brand.";
const DAY: &str = "%B %-d";

#[derive(Serialize, utoipa::ToSchema)]
pub struct ChoiceBrand {
    pub id: Uuid,
    pub name: Option<String>,
    pub color: Option<String>,
    pub posts: usize,
    pub planned: usize,
    pub lost_plans: usize,
    pub is_chosen: bool,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct BrandChoiceView {
    pub plan: PlanKind,
    pub max: i64,
    pub last_day: Option<String>,
    pub old_plan: Option<PlanKind>,
    pub brands: Vec<ChoiceBrand>,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct ChosenBrand {
    pub id: Uuid,
}

add_body_rules! {
    ChosenBrand => object().field("id", build_uuid_rule());
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct BrandWaitView {
    pub day: String,
    pub has_started: bool,
}

struct Choice {
    turns: Vec<BrandTurn>,
    from: DateTime<Utc>,
    plan: PlanKind,
    max: i64,
}

pub fn build_routes() -> Router<Arc<AppState>> {
    let choice = get(read_brand_choice).post(save_brand_choice);
    Router::new().route("/account/brands/choice", choice)
}

fn get_billing(state: &AppState) -> Option<&BillingService> {
    state.marketing.credits.as_ref()?.billing.as_deref()
}

pub async fn update_waits(state: &AppState, workspace_id: Uuid) -> Result<(), DomainError> {
    match get_billing(state) {
        Some(billing) => billing.update_waits(workspace_id).await,
        None => Ok(()),
    }
}

pub async fn load_wait(
    state: &AppState,
    id: Uuid,
    now: DateTime<Utc>,
) -> Result<Option<BrandWaitView>, DomainError> {
    let from = state.accounts.waits.find_brand_wait(id).await?;
    Ok(from.map(|from| BrandWaitView {
        day: from.format(DAY).to_string(),
        has_started: from <= now,
    }))
}

async fn find_choice(
    state: &AppState,
    workspace_id: Uuid,
    now: DateTime<Utc>,
) -> Result<Option<Choice>, DomainError> {
    let Some(billing) = get_billing(state) else {
        return Ok(None);
    };
    let waits = &state.accounts.waits;
    let since = find_month_start(now);
    let turns = waits.list_brand_turns(workspace_id, since).await?;
    let Some(from) = find_choice_start(&turns, now) else {
        return Ok(None);
    };
    let open = billing.load_open(workspace_id).await?;
    Ok(open.map(|open| Choice {
        turns,
        from,
        plan: open.plan,
        max: billing.prices.count_brands(open.plan),
    }))
}

pub async fn can_choose_brand(state: &AppState, signed_in: &SignedIn) -> Result<bool, DomainError> {
    let is_owner = signed_in.role == MemberRole::Owner;
    let found = find_choice(state, signed_in.tenant.id, Utc::now()).await?;
    Ok(is_owner && found.is_some())
}

async fn find_open_choice(
    state: &AppState,
    headers: &HeaderMap,
    now: DateTime<Utc>,
) -> Result<Choice, DomainError> {
    let signed_in = load_signed_in(headers, state).await?;
    if signed_in.role != MemberRole::Owner {
        return Err(DomainError::Forbidden(OWNER_ONLY.to_string()));
    }
    let found = find_choice(state, signed_in.tenant.id, now).await?;
    found.ok_or_else(|| DomainError::NotFound(MISSING_CHOICE.to_string()))
}

async fn build_choice_brand(
    state: &AppState,
    turn: &BrandTurn,
    from: DateTime<Utc>,
) -> Result<ChoiceBrand, DomainError> {
    let brand = state.marketing.brands.find_brand(turn.id).await?.details;
    let (posts, planned) = match &state.marketing.posts.service {
        Some(service) => (
            service.posts.list_posts(turn.id).await?.len(),
            service.posts.list_planned(turn.id).await?,
        ),
        None => (0, Vec::new()),
    };
    let plans = planned.iter().filter_map(|post| post.plan.as_ref());
    let times: Vec<_> = plans.map(|plan| plan.goes_out_at).collect();
    let count_later = |day| times.iter().filter(|time| **time > day).count();
    Ok(ChoiceBrand {
        id: turn.id,
        name: Some(brand.name).filter(|name| !name.is_empty()),
        color: brand.colors.into_iter().next(),
        posts,
        planned: count_later(Utc::now()),
        lost_plans: count_later(from),
        is_chosen: turn.waits_from.is_none(),
    })
}

#[utoipa::path(get, path = "/api/v1/account/brands/choice", tag = "Account",
    responses((status = 200, body = BrandChoiceView, description = "The brands of an account with too many brands for its plan"),
              (status = 404, description = "The account has no choice to make")))]
pub async fn read_brand_choice(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> ApiResult<Json<BrandChoiceView>> {
    let now = Utc::now();
    let choice = find_open_choice(&state, &headers, now).await?;
    let mut brands = Vec::with_capacity(choice.turns.len());
    for turn in &choice.turns {
        brands.push(build_choice_brand(&state, turn, choice.from).await?);
    }
    let has_time = choice.from > now;
    let enough = i64::try_from(brands.len()).unwrap_or(i64::MAX) - 1;
    let billing = get_billing(&state).filter(|_| has_time);
    let old = billing.and_then(|billing| billing.prices.find_more_brands(enough));
    Ok(Json(BrandChoiceView {
        plan: choice.plan,
        max: choice.max,
        last_day: has_time.then(|| choice.from.format(DAY).to_string()),
        old_plan: old.map(|offer| offer.plan),
        brands,
    }))
}

#[utoipa::path(post, path = "/api/v1/account/brands/choice", tag = "Account", request_body = ChosenBrand,
    responses((status = 204, description = "This brand stays open. The other brands wait"),
              (status = 404, description = "The account has no choice to make, or not this brand")))]
pub async fn save_brand_choice(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    ValidJson(chosen): ValidJson<ChosenBrand>,
) -> ApiResult<StatusCode> {
    let now = Utc::now();
    let choice = find_open_choice(&state, &headers, now).await?;
    if !choice.turns.iter().any(|turn| turn.id == chosen.id) {
        return Err(DomainError::NotFound(MISSING_BRAND.to_string()).into());
    }
    let rules = WaitRules {
        max: choice.max,
        from: choice.from,
        now,
    };
    let waits = build_waits(&choice.turns, Some(chosen.id), rules);
    state.accounts.waits.save_brand_waits(&waits, now).await?;
    Ok(StatusCode::NO_CONTENT)
}
