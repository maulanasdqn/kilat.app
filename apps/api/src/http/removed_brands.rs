use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::routing::post;
use axum::{Json, Router};
use chrono::Utc;
use kilat_core::domain::account::{MemberRole, SignedIn};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::own_brand::BrandOwner;
use kilat_core::domain::removed_brand::{format_last_day, RestoreResult, RestoreRules};
use serde::Serialize;
use uuid::Uuid;

use super::access::load_signed_in;
use super::account_routes::{build_person, PersonResponse};
use super::brand_choice::update_waits;
use super::brand_room::load_room;
use super::error::ApiResult;
use super::own_brands::{FULL_PLAN, MISSING_BRAND};
use super::AppState;

const OWNER_ONLY: &str = "Only the owner of the account can remove a brand.";
const LAST_BRAND: &str = "An account has one brand or more. Add another brand first.";
const MISSING_REMOVED: &str = "kilat cannot bring this brand back.";

#[derive(Serialize, utoipa::ToSchema)]
pub struct RemovedBrandView {
    pub id: Uuid,
    pub name: Option<String>,
    pub color: Option<String>,
    pub last_day: String,
}

pub fn build_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/account/brands/{id}/remove", post(remove_own_brand))
        .route("/account/brands/{id}/restore", post(restore_own_brand))
}

pub async fn list_removed(
    state: &AppState,
    person_id: Uuid,
) -> Result<Vec<RemovedBrandView>, DomainError> {
    let removals = &state.accounts.removals;
    let rows = removals.list_removed_brands(person_id, Utc::now()).await?;
    let mut views = Vec::with_capacity(rows.len());
    for row in rows {
        let brand = state.marketing.brands.find_brand(row.id).await?.details;
        views.push(RemovedBrandView {
            id: row.id,
            name: Some(brand.name).filter(|name| !name.is_empty()),
            color: brand.colors.into_iter().next(),
            last_day: format_last_day(row.removed_at),
        });
    }
    Ok(views)
}

async fn load_owner(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<(SignedIn, Vec<Uuid>), DomainError> {
    let signed_in = load_signed_in(headers, state).await?;
    if signed_in.role != MemberRole::Owner {
        return Err(DomainError::Forbidden(OWNER_ONLY.to_string()));
    }
    let brands = &state.accounts.brands;
    let own = brands.list_own_brands(signed_in.person.id).await?;
    Ok((signed_in, own))
}

#[utoipa::path(post, path = "/api/v1/account/brands/{id}/remove", tag = "Account",
    responses((status = 200, body = PersonResponse, description = "Removed the brand. Another brand is open"),
              (status = 400, description = "The account has only this brand"),
              (status = 403, description = "The person is not the owner"),
              (status = 404, description = "The account does not have this brand")))]
pub async fn remove_own_brand(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<PersonResponse>> {
    let (signed_in, own) = load_owner(&state, &headers).await?;
    if !own.contains(&id) {
        return Err(DomainError::NotFound(MISSING_BRAND.to_string()).into());
    }
    let owner = BrandOwner {
        person_id: signed_in.person.id,
        workspace_id: id,
    };
    let removals = &state.accounts.removals;
    if !removals.remove_own_brand(owner, Utc::now()).await? {
        return Err(DomainError::InvalidInput(LAST_BRAND.to_string()).into());
    }
    let signed_in = load_signed_in(&headers, &state).await?;
    update_waits(&state, signed_in.tenant.id).await?;
    Ok(Json(build_person(&state, &signed_in).await))
}

#[utoipa::path(post, path = "/api/v1/account/brands/{id}/restore", tag = "Account",
    responses((status = 200, body = PersonResponse, description = "The brand is back"),
              (status = 402, description = "The plan has no free place"),
              (status = 404, description = "kilat cannot bring the brand back")))]
pub async fn restore_own_brand(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<PersonResponse>> {
    let (signed_in, _) = load_owner(&state, &headers).await?;
    let room = load_room(&state, &signed_in, 0).await?;
    let owner = BrandOwner {
        person_id: signed_in.person.id,
        workspace_id: id,
    };
    let rules = RestoreRules {
        max: room.max,
        now: Utc::now(),
    };
    let removals = &state.accounts.removals;
    match removals.restore_own_brand(owner, rules).await? {
        RestoreResult::Restored => {
            update_waits(&state, signed_in.tenant.id).await?;
            Ok(Json(build_person(&state, &signed_in).await))
        }
        RestoreResult::Full => Err(DomainError::QuotaExceeded(FULL_PLAN.to_string()).into()),
        RestoreResult::Missing => Err(DomainError::NotFound(MISSING_REMOVED.to_string()).into()),
    }
}
