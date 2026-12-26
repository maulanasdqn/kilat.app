use std::sync::Arc;

use axum::extract::{Query, State};
use axum::Json;
use serde::Deserialize;

use super::auth::AdminAuth;
use super::error::ApiResult;
use super::pagination::{build_page_reply, PageCount};
use super::AppState;
use kilat_core::domain::entity::{CacheStats, CarrierDetails, Job, QueueStats};
use kilat_core::domain::job_options::JobQuery;
use kilat_core::domain::job_status::JobStatus;
use paginator_axum::PaginatedJson;

#[utoipa::path(get, path = "/api/v1/admin/queue/stats", tag = "Admin",
    security(("api_key" = [])),
    responses((status = 200, body = QueueStats)))]
pub async fn get_queue_stats(
    _admin: AdminAuth,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<QueueStats>> {
    let result = state.queue.queue_stats().await?;
    Ok(Json(result))
}

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct RetryDeadQuery {
    #[serde(default = "get_default_retry_limit")]
    pub limit: usize,
}

fn get_default_retry_limit() -> usize {
    100
}

#[utoipa::path(post, path = "/api/v1/admin/queue/retry-dead", tag = "Admin",
    security(("api_key" = [])), params(RetryDeadQuery),
    responses((status = 200, body = Value)))]
pub async fn retry_dead(
    _admin: AdminAuth,
    State(state): State<Arc<AppState>>,
    Query(q): Query<RetryDeadQuery>,
) -> ApiResult<Json<serde_json::Value>> {
    let retried = state.queue.retry_dead(q.limit.min(1000)).await?;
    Ok(Json(serde_json::json!({ "retried": retried })))
}

#[utoipa::path(get, path = "/api/v1/admin/carriers", tag = "Admin",
    security(("api_key" = [])),
    responses((status = 200, body = Vec<CarrierDetails>)))]
pub async fn list_carriers(
    _admin: AdminAuth,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<Vec<CarrierDetails>>> {
    let carriers = state.carrier_client.list_carriers().await?;
    Ok(Json(carriers))
}

#[utoipa::path(get, path = "/api/v1/admin/metrics", tag = "Admin",
    security(("api_key" = [])),
    responses((status = 200, body = kilat_core::infrastructure::metrics::Metrics)))]
pub async fn get_metrics(
    _admin: AdminAuth,
    State(state): State<Arc<AppState>>,
) -> Json<kilat_core::infrastructure::metrics::Metrics> {
    Json(state.metrics.snapshot())
}

#[utoipa::path(get, path = "/api/v1/admin/cache", tag = "Admin",
    security(("api_key" = [])),
    responses((status = 200, body = CacheStats)))]
pub async fn get_cache_stats(
    _admin: AdminAuth,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<CacheStats>> {
    let result = state.response_cache.stats().await?;
    Ok(Json(result))
}

#[utoipa::path(delete, path = "/api/v1/admin/cache", tag = "Admin",
    security(("api_key" = [])),
    responses((status = 200, body = Value)))]
pub async fn flush_cache(
    _admin: AdminAuth,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<serde_json::Value>> {
    let flushed = state.response_cache.flush().await?;
    Ok(Json(serde_json::json!({ "flushed": flushed })))
}

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct AdminJobsQuery {
    pub status: Option<JobStatus>,
    pub tenant_id: Option<uuid::Uuid>,
    #[serde(default = "get_default_admin_page")]
    pub page: i64,
    #[serde(default = "get_admin_per_page")]
    pub per_page: i64,
}

fn get_default_admin_page() -> i64 {
    1
}
fn get_admin_per_page() -> i64 {
    50
}

#[utoipa::path(get, path = "/api/v1/admin/jobs", tag = "Admin",
    security(("api_key" = [])), params(AdminJobsQuery),
    responses((status = 200, body = super::openapi::PaginatedJobs)))]
pub async fn list_all_jobs(
    _admin: AdminAuth,
    State(state): State<Arc<AppState>>,
    Query(q): Query<AdminJobsQuery>,
) -> ApiResult<PaginatedJson<Job>> {
    let per_page = q.per_page.clamp(1, 100);
    let page = q.page.max(1);
    let query = JobQuery {
        status: q.status,
        limit: per_page,
        offset: (page - 1) * per_page,
    };
    let jobs = state.job_repo.list_all(q.tenant_id, &query).await?;
    let total = state.job_repo.count_all(q.status, q.tenant_id).await?;
    let count = PageCount {
        page,
        per_page,
        total,
    };
    Ok(build_page_reply(jobs, count))
}
