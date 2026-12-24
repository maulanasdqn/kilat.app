use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use serde::Serialize;
use serde_json::{json, Value};

use super::AppState;

#[utoipa::path(get, path = "/api/v1/health", tag = "Health", operation_id = "health",
    responses((status = 200, description = "Service health", body = Value)))]
pub async fn get_health() -> Json<Value> {
    Json(json!({ "status": "ok", "version": env!("CARGO_PKG_VERSION") }))
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct ReadinessResponse {
    pub status: &'static str,
    pub version: &'static str,
    pub checks: ReadinessChecks,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct ReadinessChecks {
    pub surrealdb: CheckResult,
    pub rabbitmq: CheckResult,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct CheckResult {
    pub status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latency_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[utoipa::path(get, path = "/api/v1/health/ready", tag = "Health", operation_id = "readiness",
    responses((status = 200, description = "Service ready", body = ReadinessResponse),
              (status = 503, description = "Service degraded", body = ReadinessResponse)))]
pub async fn get_readiness(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let (database_result, queue_result) = tokio::join!(
        report_surrealdb_status(&state),
        report_rabbitmq_status(&state)
    );

    let all_healthy = database_result.status == "ok" && queue_result.status == "ok";

    let response = ReadinessResponse {
        status: if all_healthy { "ready" } else { "degraded" },
        version: env!("CARGO_PKG_VERSION"),
        checks: ReadinessChecks {
            surrealdb: database_result,
            rabbitmq: queue_result,
        },
    };

    let status = if all_healthy {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };

    (status, Json(response))
}

async fn report_surrealdb_status(state: &AppState) -> CheckResult {
    let start = std::time::Instant::now();
    match state.tenant_repo.find_by_id(uuid::Uuid::nil()).await {
        Ok(_) | Err(kilat_core::domain::error::DomainError::NotFound(_)) => CheckResult {
            status: "ok",
            latency_ms: Some(start.elapsed().as_millis() as u64),
            error: None,
        },
        Err(e) => CheckResult {
            status: "error",
            latency_ms: Some(start.elapsed().as_millis() as u64),
            error: Some(e.to_string()),
        },
    }
}

async fn report_rabbitmq_status(state: &AppState) -> CheckResult {
    let start = std::time::Instant::now();
    match state.queue.queue_stats().await {
        Ok(_) => CheckResult {
            status: "ok",
            latency_ms: Some(start.elapsed().as_millis() as u64),
            error: None,
        },
        Err(e) => CheckResult {
            status: "error",
            latency_ms: Some(start.elapsed().as_millis() as u64),
            error: Some(e.to_string()),
        },
    }
}
