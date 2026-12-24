use std::sync::Arc;

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use serde::Deserialize;

use super::auth::AuthenticatedTenant;
use super::error::ApiError;
use super::job_wait::wait_for_job;
use super::jobs::CreateJobRequest;
use super::AppState;
use kilat_core::domain::job_status::JobStatus;

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct ScrapeQuery {
    #[serde(default = "get_default_timeout_ms")]
    pub timeout_ms: u64,
}

fn get_default_timeout_ms() -> u64 {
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

    let timeout = std::time::Duration::from_millis(query.timeout_ms);
    let Some(finished) = wait_for_job(&state, job.id, timeout).await? else {
        return Ok((
            StatusCode::REQUEST_TIMEOUT,
            Json(serde_json::json!({"error": "scrape timed out", "job_id": job.id})),
        ));
    };
    if finished.status == JobStatus::Completed {
        return Ok((
            StatusCode::OK,
            Json(serde_json::json!({
                "job_id": finished.id, "status": "completed", "result": finished.result,
            })),
        ));
    }
    Ok((
        StatusCode::UNPROCESSABLE_ENTITY,
        Json(serde_json::json!({
            "job_id": finished.id, "status": finished.status, "error": finished.error,
        })),
    ))
}
