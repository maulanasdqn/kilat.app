use std::sync::Arc;
use std::time::Instant;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::auth::AuthenticatedTenant;
use super::error::{ApiError, ApiResult};
use super::jobs::CreateJobRequest;
use super::AppState;
use kilat_core::domain::entity::Job;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::job_status::JobStatus;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct SimpleScrapeRequest {
    pub url: String,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct SimpleScrapeResponse {
    pub url: String,
    pub final_url: String,
    pub status: u16,
    pub html: String,
    pub html_length: usize,
    pub elapsed_ms: u64,
}

static SIMPLE_CLIENT: std::sync::OnceLock<reqwest::Client> = std::sync::OnceLock::new();

fn build_simple_client() -> reqwest::Client {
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
    Json(body): Json<SimpleScrapeRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let client = SIMPLE_CLIENT.get_or_init(build_simple_client);
    let started = Instant::now();

    let response = client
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
    Json(body): Json<BatchRequest>,
) -> ApiResult<(StatusCode, Json<BatchResponse>)> {
    if body.jobs.is_empty() {
        return Err(DomainError::InvalidInput("jobs array is empty".into()).into());
    }
    if body.jobs.len() > 100 {
        return Err(DomainError::InvalidInput("max 100 jobs per batch".into()).into());
    }

    let mut handles = Vec::with_capacity(body.jobs.len());
    for item in body.jobs {
        let svc = state.scrape_service.clone();
        let t = tenant.0.clone();
        handles.push(tokio::spawn(async move {
            svc.submit_job(
                &t,
                &item.scrape,
                item.priority,
                item.max_retries,
                item.scheduled_at,
            )
            .await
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

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct UpdatePriorityRequest {
    pub priority: i16,
}

#[utoipa::path(patch, path = "/api/v1/jobs/{id}/priority", tag = "Jobs",
    security(("api_key" = [])), request_body = UpdatePriorityRequest,
    params(("id" = Uuid, Path, description = "Job ID")),
    responses((status = 200, body = Value)))]
pub async fn update_priority(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdatePriorityRequest>,
) -> ApiResult<Json<serde_json::Value>> {
    state
        .scrape_service
        .update_priority(tenant.0.id, id, body.priority)
        .await?;
    Ok(Json(
        serde_json::json!({ "updated": true, "priority": body.priority }),
    ))
}

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct ScrapeQuery {
    #[serde(default = "default_timeout_ms")]
    pub timeout_ms: u64,
}

fn default_timeout_ms() -> u64 {
    60_000
}

#[utoipa::path(post, path = "/api/v1/scrape", tag = "Jobs",
    security(("api_key" = [])), params(ScrapeQuery),
    request_body = CreateJobRequest,
    responses((status = 200, body = Value),
              (status = 408, description = "Scrape timed out")))]
pub async fn scrape_sync(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    Query(query): Query<ScrapeQuery>,
    Json(body): Json<CreateJobRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let job = state
        .scrape_service
        .submit_job(
            &tenant.0,
            &body.scrape,
            body.priority,
            body.max_retries,
            body.scheduled_at,
        )
        .await?;

    let deadline = tokio::time::Instant::now() + std::time::Duration::from_millis(query.timeout_ms);
    let mut interval = std::time::Duration::from_millis(100);

    loop {
        if tokio::time::Instant::now() >= deadline {
            return Ok((
                StatusCode::REQUEST_TIMEOUT,
                Json(serde_json::json!({"error": "scrape timed out", "job_id": job.id})),
            ));
        }

        tokio::time::sleep(interval).await;
        interval = (interval * 2).min(std::time::Duration::from_secs(2));

        let current = state.job_repo.find_by_id(job.id).await?;
        let Some(current) = current else {
            return Err(DomainError::NotFound("job disappeared".into()).into());
        };

        match current.status {
            JobStatus::Completed => {
                return Ok((
                    StatusCode::OK,
                    Json(serde_json::json!({
                        "job_id": current.id, "status": "completed", "result": current.result,
                    })),
                ));
            }
            JobStatus::Failed | JobStatus::Dead => {
                return Ok((
                    StatusCode::UNPROCESSABLE_ENTITY,
                    Json(serde_json::json!({
                        "job_id": current.id, "status": current.status, "error": current.error,
                    })),
                ));
            }
            _ => {}
        }
    }
}
