use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use kilat_core::domain::account::MemberRole;
use kilat_core::domain::brand_profile::SetupStep;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::own_brand::BrandOwner;
use kilat_core::domain::post_plan::LocalTime;
use kilat_core::domain::removed_brand::format_last_day;
use kilat_core::infrastructure::secret_token::build_token_hash;
use serde::Serialize;
use uuid::Uuid;

use super::access::load_signed_in;
use super::brand_choice::{self, can_choose_brand, load_wait, BrandWaitView};
use super::brand_room::{load_room, BrandLimit, BrandOffer};
use super::error::ApiResult;
use super::marketing::post_waiting::load_waiting;
use super::person_answer::{build_person, PersonResponse};
use super::removed_brands::{self, list_removed, RemovedBrandView};
use super::session_cookie::find_session_token;
use super::shared_credits::{list_shared_credits, SharedCredits};
use super::AppState;

pub const MISSING_BRAND: &str = "kilat does not have this brand in your account.";
pub const FULL_PLAN: &str = "Your plan has no more brands.";

#[derive(Serialize, utoipa::ToSchema)]
pub struct OwnBrandView {
    pub id: Uuid,
    pub name: Option<String>,
    pub color: Option<String>,
    pub is_open: bool,
    pub is_in_setup: bool,
    pub waiting: usize,
    pub planned: usize,
    pub next_time: Option<LocalTime>,
    pub wait: Option<BrandWaitView>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct OwnBrandsView {
    pub brands: Vec<OwnBrandView>,
    pub removed: Vec<RemovedBrandView>,
    pub can_remove: bool,
    pub last_day: String,
    pub credits_left: Option<i64>,
    pub shared_credits: Vec<SharedCredits>,
    pub can_add: bool,
    pub can_choose: bool,
    pub offer: Option<BrandOffer>,
    pub limit: Option<BrandLimit>,
}

pub fn build_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/account/brands",
            get(list_own_brands).post(create_own_brand),
        )
        .route("/account/brands/{id}/open", post(open_own_brand))
        .route("/account/brands/posts/{id}", post(open_post_brand))
        .merge(removed_brands::build_routes())
}

async fn load_brand_view(
    state: &AppState,
    (id, open_id, person_id): (Uuid, Uuid, Uuid),
    now: DateTime<Utc>,
) -> Result<OwnBrandView, DomainError> {
    let brand = state.marketing.brands.find_brand(id).await?;
    let mut view = OwnBrandView {
        id,
        name: Some(brand.details.name).filter(|name| !name.is_empty()),
        color: brand.details.colors.into_iter().next(),
        is_open: id == open_id,
        is_in_setup: matches!(brand.details.step, SetupStep::Check | SetupStep::Rivals),
        waiting: 0,
        planned: 0,
        next_time: None,
        wait: load_wait(state, id, now).await?,
    };
    if let Some(service) = &state.marketing.posts.service {
        view.waiting = load_waiting(state, (id, Some(person_id)), now).await?.len();
        let planned = service.posts.list_planned(id).await?;
        let plans = planned.iter().filter_map(|post| post.plan.as_ref());
        let next = plans.filter(|plan| plan.goes_out_at > now);
        view.planned = next.clone().count();
        let next = next.min_by_key(|plan| plan.goes_out_at);
        view.next_time = next.map(|plan| plan.build_local(now));
    }
    Ok(view)
}

fn count_brands(ids: &[Uuid]) -> i64 {
    i64::try_from(ids.len()).unwrap_or(i64::MAX)
}

#[utoipa::path(get, path = "/api/v1/account/brands", tag = "Account",
    responses((status = 200, body = OwnBrandsView, description = "The brands of this account. The first brand is first")))]
pub async fn list_own_brands(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> ApiResult<Json<OwnBrandsView>> {
    let signed_in = load_signed_in(&headers, &state).await?;
    let ids = state
        .accounts
        .brands
        .list_own_brands(signed_in.person.id)
        .await?;
    let brands = &state.accounts.brands;
    let of_account = brands.list_account_brands(signed_in.tenant.id).await?;
    let count = count_brands(&of_account);
    let room = load_room(&state, &signed_in, count).await?;
    let (now, open_id) = (Utc::now(), signed_in.tenant.id);
    let person_id = signed_in.person.id;
    let shared_credits = match room.credits_left {
        Some(_) => list_shared_credits(&state, &ids, now).await?,
        None => Vec::new(),
    };
    let mut brands = Vec::with_capacity(ids.len());
    for id in ids {
        brands.push(load_brand_view(&state, (id, open_id, person_id), now).await?);
    }
    let is_owner = signed_in.role == MemberRole::Owner;
    let removed = list_removed(&state, signed_in.person.id).await?;
    Ok(Json(OwnBrandsView {
        brands,
        removed,
        can_remove: is_owner && count > 1,
        last_day: format_last_day(now),
        credits_left: room.credits_left,
        shared_credits,
        can_add: is_owner && count < room.max,
        limit: room.limit,
        can_choose: can_choose_brand(&state, &signed_in).await?,
        offer: room.offer.filter(|_| is_owner && count >= room.max),
    }))
}

async fn open_brand(state: &AppState, headers: &HeaderMap, id: Uuid) -> ApiResult<PersonResponse> {
    let token = find_session_token(headers).ok_or(DomainError::Unauthorized)?;
    let brands = &state.accounts.brands;
    let is_open = brands.open_own_brand(&build_token_hash(&token), id).await?;
    if !is_open {
        return Err(DomainError::NotFound(MISSING_BRAND.to_string()).into());
    }
    let signed_in = load_signed_in(headers, state).await?;
    Ok(build_person(state, &signed_in).await)
}

#[utoipa::path(post, path = "/api/v1/account/brands", tag = "Account",
    responses((status = 201, body = PersonResponse, description = "Added a brand and opened it"),
              (status = 402, description = "The plan has no more brands")))]
pub async fn create_own_brand(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> ApiResult<(StatusCode, Json<PersonResponse>)> {
    let signed_in = load_signed_in(&headers, &state).await?;
    let room = load_room(&state, &signed_in, 0).await?;
    let owner = BrandOwner {
        person_id: signed_in.person.id,
        workspace_id: signed_in.tenant.id,
    };
    let brands = &state.accounts.brands;
    let created = brands.create_own_brand(owner, room.max).await?;
    let id = created.ok_or_else(|| DomainError::QuotaExceeded(FULL_PLAN.to_string()))?;
    let person = open_brand(&state, &headers, id).await?;
    Ok((StatusCode::CREATED, Json(person)))
}

#[utoipa::path(post, path = "/api/v1/account/brands/{id}/open", tag = "Account",
    responses((status = 200, body = PersonResponse, description = "Opened the brand"),
              (status = 404, description = "The account does not have this brand")))]
pub async fn open_own_brand(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<PersonResponse>> {
    Ok(Json(open_brand(&state, &headers, id).await?))
}

#[utoipa::path(post, path = "/api/v1/account/brands/posts/{id}", tag = "Account",
    responses((status = 200, body = PersonResponse, description = "Opened the brand of the post"),
              (status = 404, description = "No brand of the account has this post")))]
pub async fn open_post_brand(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<PersonResponse>> {
    let signed_in = load_signed_in(&headers, &state).await?;
    let (person_id, open_id) = (signed_in.person.id, signed_in.tenant.id);
    let found = state.accounts.brands.find_post_brand(person_id, id).await?;
    let brand_id = found.filter(|id| *id != open_id);
    let brand_id = brand_id.ok_or_else(|| DomainError::NotFound(MISSING_BRAND.to_string()))?;
    Ok(Json(open_brand(&state, &headers, brand_id).await?))
}

#[derive(utoipa::OpenApi)]
#[openapi(paths(
    list_own_brands,
    create_own_brand,
    open_own_brand,
    open_post_brand,
    removed_brands::remove_own_brand,
    removed_brands::restore_own_brand,
    brand_choice::read_brand_choice,
    brand_choice::save_brand_choice
))]
pub struct OwnBrandDoc;
