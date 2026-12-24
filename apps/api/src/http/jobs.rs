use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::IntoResponse;
use axum::Json;
use chrono::{DateTime, Utc};
use serde::Deserialize;
use uuid::Uuid;

use super::auth::AuthenticatedTenant;
use super::error::{ApiError, ApiResult};
use super::pagination::PaginatedResponse;
use super::AppState;
use kilat_core::domain::entity::{Job, ScrapeJobRequest};
use kilat_core::domain::job_status::JobStatus;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct CreateJobRequest {
    #[serde(flatten)]
    pub scrape: ScrapeJobRequest,
    #[serde(default = "get_default_priority")]
    pub priority: i16,
    #[serde(default = "get_default_max_retries")]
    pub max_retries: i32,
    pub scheduled_at: Option<DateTime<Utc>>,
}

fn get_default_priority() -> i16 {
    5
}
fn get_default_max_retries() -> i32 {
    2
}

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct ListJobsQuery {
    pub status: Option<JobStatus>,
    #[serde(default = "get_default_page")]
    pub page: i64,
    #[serde(default = "get_default_per_page")]
    pub per_page: i64,
}

fn get_default_page() -> i64 {
    1
}
fn get_default_per_page() -> i64 {
    20
}

fn build_rate_limit_headers(limit: i32, remaining: i64, reset_epoch: i64) -> HeaderMap {
    let mut headers = HeaderMap::new();
    if let Ok(v) = HeaderValue::from_str(&limit.to_string()) {
        headers.insert("x-ratelimit-limit", v);
    }
    if let Ok(v) = HeaderValue::from_str(&remaining.max(0).to_string()) {
        headers.insert("x-ratelimit-remaining", v);
    }
    if let Ok(v) = HeaderValue::from_str(&reset_epoch.to_string()) {
        headers.insert("x-ratelimit-reset", v);
    }
    headers
}

#[utoipa::path(post, path = "/api/v1/jobs", tag = "Jobs",
    security(("api_key" = [])), request_body = CreateJobRequest,
    responses((status = 201, body = Job)))]
pub async fn create_job(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    Json(body): Json<CreateJobRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let priority = body.priority.clamp(0, 10);
    let max_retries = body.max_retries.clamp(0, 10);
    let job = state
        .scrape_service
        .submit_job(
            &tenant.0,
            &body.scrape,
            priority,
            max_retries,
            body.scheduled_at,
        )
        .await?;

    let rl = state
        .rate_limiter
        .get_rate_limit(&tenant.0.id, tenant.0.rate_limit_rpm)
        .await
        .unwrap_or(kilat_core::domain::entity::RateLimitDetails {
            limit: tenant.0.rate_limit_rpm,
            remaining: 0,
            reset_epoch: 0,
        });

    let headers = build_rate_limit_headers(rl.limit, rl.remaining, rl.reset_epoch);
    Ok((StatusCode::CREATED, headers, Json(job)))
}

#[utoipa::path(get, path = "/api/v1/jobs", tag = "Jobs",
    security(("api_key" = [])), params(ListJobsQuery),
    responses((status = 200, body = super::openapi::PaginatedJobs)))]
pub async fn list_jobs(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    Query(q): Query<ListJobsQuery>,
) -> ApiResult<Json<PaginatedResponse<Job>>> {
    let per_page = q.per_page.clamp(1, 100);
    let page = q.page.max(1);
    let offset = (page - 1) * per_page;
    let jobs = state
        .scrape_service
        .list_jobs(tenant.0.id, q.status, per_page, offset)
        .await?;
    let total = state
        .job_repo
        .count_by_tenant(tenant.0.id, q.status)
        .await?;
    Ok(Json(PaginatedResponse::new(jobs, page, per_page, total)))
}

#[utoipa::path(get, path = "/api/v1/jobs/{id}", tag = "Jobs",
    security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Job ID")),
    responses((status = 200, body = Job)))]
pub async fn get_job(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Job>> {
    let job = state.scrape_service.get_job(tenant.0.id, id).await?;
    Ok(Json(job))
}

#[utoipa::path(delete, path = "/api/v1/jobs/{id}", tag = "Jobs",
    security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Job ID")),
    responses((status = 200, body = Value)))]
pub async fn cancel_job(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<serde_json::Value>> {
    state.scrape_service.cancel_job(tenant.0.id, id).await?;
    Ok(Json(serde_json::json!({ "cancelled": true })))
}
