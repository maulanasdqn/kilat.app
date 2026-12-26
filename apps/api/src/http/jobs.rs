use crate::http::valid_json::ValidJson;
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
use super::pagination::{build_page_reply, PageCount};
use super::AppState;
use crate::add_body_rules;
use crate::http::body_rules::build_name_rule;
use crate::http::body_rules::build_range_rule;
use crate::http::body_rules::build_whole_rule;
use crate::http::domain_rules::job_rules::add_scrape_fields;
use kilat_core::domain::entity::{Job, ScrapeJobRequest};
use kilat_core::domain::job_options::{JobOptions, JobQuery};
use kilat_core::domain::job_status::JobStatus;
use paginator_axum::PaginatedJson;
use zod_rs::prelude::*;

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

add_body_rules! {
    CreateJobRequest => build_job_rules();
}

impl CreateJobRequest {
    pub fn to_job_options(&self) -> JobOptions {
        JobOptions {
            priority: self.priority,
            max_retries: self.max_retries,
            scheduled_at: self.scheduled_at,
        }
    }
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
    ValidJson(body): ValidJson<CreateJobRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let options = JobOptions {
        priority: body.priority.clamp(0, 10),
        max_retries: body.max_retries.clamp(0, 10),
        scheduled_at: body.scheduled_at,
    };
    let job = state
        .scrape_service
        .submit_job(&tenant.0, &body.scrape, &options)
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
) -> ApiResult<PaginatedJson<Job>> {
    let per_page = q.per_page.clamp(1, 100);
    let page = q.page.max(1);
    let query = JobQuery {
        status: q.status,
        limit: per_page,
        offset: (page - 1) * per_page,
    };
    let jobs = state.scrape_service.list_jobs(tenant.0.id, &query).await?;
    let total = state
        .job_repo
        .count_by_tenant(tenant.0.id, q.status)
        .await?;
    let count = PageCount {
        page,
        per_page,
        total,
    };
    Ok(build_page_reply(jobs, count))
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

pub fn build_job_rules() -> ObjectSchema {
    add_scrape_fields(object())
        .optional_field(
            "priority",
            build_range_rule(f64::from(i16::MIN), f64::from(i16::MAX)),
        )
        .optional_field("max_retries", build_whole_rule())
        .optional_field("scheduled_at", build_name_rule())
}
