use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::marketing::{Ad, AdDraft, Technique};
use kilat_sources::csv_import::parse_ads;
use kilat_sources::draft_check::validate_ads;
use uuid::Uuid;

use super::{build_not_found, ListQuery};
use crate::http::auth::AuthenticatedTenant;
use crate::http::error::ApiResult;
use crate::http::AppState;

#[utoipa::path(post, path = "/api/v1/ads", tag = "Marketing",
    security(("api_key" = [])), request_body = Vec<AdDraft>,
    responses((status = 201, body = Vec<Ad>), (status = 400, description = "Invalid row")))]
pub async fn import_ads(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    Json(drafts): Json<Vec<AdDraft>>,
) -> ApiResult<(StatusCode, Json<Vec<Ad>>)> {
    validate_ads(&drafts)?;
    save_all(&state, tenant.0.id, &drafts).await
}

#[utoipa::path(post, path = "/api/v1/ads/csv", tag = "Marketing",
    security(("api_key" = [])), request_body(content = String, content_type = "text/csv"),
    responses((status = 201, body = Vec<Ad>), (status = 400, description = "Invalid row")))]
pub async fn import_ad_csv(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    csv_text: String,
) -> ApiResult<(StatusCode, Json<Vec<Ad>>)> {
    let drafts = parse_ads(&csv_text)?;
    save_all(&state, tenant.0.id, &drafts).await
}

async fn save_all(
    state: &AppState,
    tenant_id: Uuid,
    drafts: &[AdDraft],
) -> ApiResult<(StatusCode, Json<Vec<Ad>>)> {
    let mut ads = Vec::with_capacity(drafts.len());
    for draft in drafts {
        ads.push(state.marketing.repository.save_ad(tenant_id, draft).await?);
    }
    Ok((StatusCode::CREATED, Json(ads)))
}

#[utoipa::path(get, path = "/api/v1/ads", tag = "Marketing",
    security(("api_key" = [])), params(ListQuery),
    responses((status = 200, body = Vec<Ad>)))]
pub async fn list_ads(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    Query(query): Query<ListQuery>,
) -> ApiResult<Json<Vec<Ad>>> {
    let repository = &state.marketing.repository;
    let ads = repository.list_ads(tenant.0.id, query.row_limit()).await?;
    Ok(Json(ads))
}

#[utoipa::path(post, path = "/api/v1/ads/{id}/technique", tag = "Marketing",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Ad ID")),
    responses((status = 201, body = Technique), (status = 404, description = "Not found"),
        (status = 503, description = "The chat API key is not set")))]
pub async fn create_technique(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<(StatusCode, Json<Technique>)> {
    let marketing = &state.marketing;
    let analysis = marketing.analysis.as_ref().ok_or_else(|| {
        DomainError::NotConfigured(
            "OPENROUTER_API_KEY is not set. Set it and start the API again.".to_string(),
        )
    })?;
    let ad = marketing
        .repository
        .find_ad(tenant.0.id, id)
        .await?
        .ok_or_else(|| build_not_found("ad", id))?;
    let draft = analysis.analyze_ad(&ad).await?;
    let technique = marketing.repository.create_technique(&ad, &draft).await?;
    Ok((StatusCode::CREATED, Json(technique)))
}

#[utoipa::path(get, path = "/api/v1/techniques", tag = "Marketing",
    security(("api_key" = [])), params(ListQuery),
    responses((status = 200, body = Vec<Technique>)))]
pub async fn list_techniques(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    Query(query): Query<ListQuery>,
) -> ApiResult<Json<Vec<Technique>>> {
    let repository = &state.marketing.repository;
    let techniques = repository
        .list_techniques(tenant.0.id, query.row_limit())
        .await?;
    Ok(Json(techniques))
}
