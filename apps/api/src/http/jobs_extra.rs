use crate::http::valid_json::ValidJson;
use std::sync::Arc;
use std::time::Instant;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::auth::AuthenticatedTenant;
use super::error::{ApiError, ApiResult};
use super::jobs::CreateJobRequest;
use super::AppState;
use crate::add_body_rules;
use crate::add_request_schema;
use crate::http::body_rules::LIST_LIMIT;
use crate::http::jobs::build_job_rules;
use kilat_core::domain::entity::Job;
use kilat_core::domain::error::DomainError;
use zod_rs::prelude::*;

#[derive(Debug, Deserialize, utoipa::ToSchema, ZodSchema)]
pub struct SimpleScrapeRequest {
    #[zod(max_length(16384))]
    pub url: String,
}

add_request_schema!(SimpleScrapeRequest);

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct SimpleScrapeResponse {
    pub url: String,
    pub final_url: String,
    pub status: u16,
    pub html: String,
    pub html_length: usize,
    pub elapsed_ms: u64,
}

static SCRAPE_HTTP: std::sync::OnceLock<reqwest::Client> = std::sync::OnceLock::new();

fn build_scrape_http() -> reqwest::Client {
    reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(10))
        .timeout(std::time::Duration::from_secs(30))
        .redirect(reqwest::redirect::Policy::limited(10))
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36")
        .build()
        .expect("failed to build simple scrape client")
}

#[utoipa::path(post, path = "/scrape", tag = "Jobs",
    security(("api_key" = [])), request_body = SimpleScrapeRequest,
    responses(
        (status = 200, body = SimpleScrapeResponse),
        (status = 422, description = "Scrape failed"),
    ))]
pub async fn scrape_simple(
    _tenant: AuthenticatedTenant,
    ValidJson(body): ValidJson<SimpleScrapeRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let http = SCRAPE_HTTP.get_or_init(build_scrape_http);
    let started = Instant::now();

    let response = http
        .get(&body.url)
        .send()
        .await
        .map_err(|e| DomainError::Upstream(format!("fetch failed: {e}")))?;

    let status = response.status().as_u16();
    let final_url = response.url().to_string();

    let html = response
        .text()
        .await
        .map_err(|e| DomainError::Upstream(format!("failed to read body: {e}")))?;

    let elapsed_ms = started.elapsed().as_millis() as u64;
    let html_length = html.len();

    Ok((
        StatusCode::OK,
        Json(SimpleScrapeResponse {
            url: body.url,
            final_url,
            status,
            html,
            html_length,
            elapsed_ms,
        }),
    ))
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct BatchRequest {
    pub jobs: Vec<CreateJobRequest>,
}

add_body_rules! {
    BatchRequest => object().field("jobs", array(build_job_rules()).max(LIST_LIMIT));
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct BatchResponse {
    pub job_ids: Vec<Uuid>,
}

#[utoipa::path(post, path = "/api/v1/jobs/batch", tag = "Jobs",
    security(("api_key" = [])), request_body = BatchRequest,
    responses((status = 201, body = BatchResponse)))]
pub async fn create_batch(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<BatchRequest>,
) -> ApiResult<(StatusCode, Json<BatchResponse>)> {
    if body.jobs.is_empty() {
        return Err(DomainError::InvalidInput("jobs array is empty".into()).into());
    }
    if body.jobs.len() > 100 {
        return Err(DomainError::InvalidInput("max 100 jobs per batch".into()).into());
    }

    let mut handles = Vec::with_capacity(body.jobs.len());
    for item in body.jobs {
        let service = state.scrape_service.clone();
        let t = tenant.0.clone();
        handles.push(tokio::spawn(async move {
            let options = item.to_job_options();
            service.submit_job(&t, &item.scrape, &options).await
        }));
    }

    let mut job_ids = Vec::with_capacity(handles.len());
    for handle in handles {
        let job = handle
            .await
            .map_err(|e| DomainError::Internal(anyhow::anyhow!("batch task panicked: {e}")))?
            .map_err(ApiError::from)?;
        job_ids.push(job.id);
    }

    Ok((StatusCode::CREATED, Json(BatchResponse { job_ids })))
}

#[utoipa::path(post, path = "/api/v1/jobs/{id}/retry", tag = "Jobs",
    security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Job ID")),
    responses((status = 200, body = Job)))]
pub async fn retry_job(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Job>> {
    let job = state.scrape_service.retry_job(tenant.0.id, id).await?;
    Ok(Json(job))
}

#[derive(Debug, Deserialize, utoipa::ToSchema, ZodSchema)]
pub struct UpdatePriorityRequest {
    #[zod(min(-32768.0), max(32767.0), int)]
    pub priority: i16,
}

add_request_schema!(UpdatePriorityRequest);

#[utoipa::path(patch, path = "/api/v1/jobs/{id}/priority", tag = "Jobs",
    security(("api_key" = [])), request_body = UpdatePriorityRequest,
    params(("id" = Uuid, Path, description = "Job ID")),
    responses((status = 200, body = Value)))]
pub async fn update_priority(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(body): ValidJson<UpdatePriorityRequest>,
) -> ApiResult<Json<serde_json::Value>> {
    state
        .scrape_service
        .update_priority(tenant.0.id, id, body.priority)
        .await?;
    Ok(Json(
        serde_json::json!({ "updated": true, "priority": body.priority }),
    ))
}
