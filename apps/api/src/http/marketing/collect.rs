use std::sync::Arc;
use std::time::Duration;

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use kilat_core::domain::entity::{Job, ScrapeJobRequest, Tenant};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::job_options::JobOptions;
use kilat_core::domain::job_status::JobStatus;
use kilat_core::domain::marketing::{Ad, Product, ProductDraft};
use kilat_core::domain::shop::Shop;
use kilat_sources::collect::{
    build_job_request, parse_rows, CollectRequest, CollectSource, CollectedRows,
};
use kilat_sources::draft_check::{validate_ads, validate_products};
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use crate::http::auth::AuthenticatedTenant;
use crate::http::error::ApiResult;
use crate::http::job_wait::wait_for_job;
use crate::http::marketing::media::start_image_copy;
use crate::http::AppState;

const COLLECT_TIMEOUT: Duration = Duration::from_secs(90);
const COLLECT_OPTIONS: JobOptions = JobOptions {
    priority: 5,
    max_retries: 1,
    scheduled_at: None,
};

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct CollectResponse {
    pub source: CollectSource,
    pub query: String,
    pub job_id: Uuid,
    pub shop: Option<Shop>,
    pub products: Vec<Product>,
    pub ads: Vec<Ad>,
}

#[derive(Debug, Default)]
struct SavedRows {
    shop: Option<Shop>,
    products: Vec<Product>,
    ads: Vec<Ad>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct CollectFailure {
    pub job_id: Uuid,
    pub error: String,
}

#[utoipa::path(post, path = "/api/v1/collect", tag = "Marketing",
    security(("api_key" = [])), request_body = CollectRequest,
    responses((status = 201, body = CollectResponse), (status = 400, description = "Invalid query"),
              (status = 422, body = CollectFailure, description = "The site blocked the page, or the page changed")))]
pub async fn create_collection(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    Json(body): Json<CollectRequest>,
) -> ApiResult<Response> {
    Ok(match fetch_rows(&state, &tenant.0, &body).await? {
        Ok(collected) => (StatusCode::CREATED, Json(collected)).into_response(),
        Err(failure) => (StatusCode::UNPROCESSABLE_ENTITY, Json(failure)).into_response(),
    })
}

pub async fn find_tenant(state: &AppState, tenant_id: Uuid) -> ApiResult<Tenant> {
    let found = state.tenant_repo.find_by_id(tenant_id).await?;
    let missing = || DomainError::NotFound(format!("tenant {tenant_id}"));
    Ok(found.ok_or_else(missing)?)
}

pub async fn run_page(
    state: &AppState,
    tenant: &Tenant,
    (request, timeout): (&ScrapeJobRequest, Duration),
) -> ApiResult<Result<(Uuid, Value), CollectFailure>> {
    let service = &state.scrape_service;
    let job = service
        .submit_job(tenant, request, &COLLECT_OPTIONS)
        .await?;
    let finished = wait_for_job(state, job.id, timeout).await?;
    let extracted = read_extracted(job.id, finished.as_ref());
    Ok(extracted
        .map(|value| (job.id, value))
        .map_err(|message| build_failure(job.id, message)))
}

pub async fn fetch_rows(
    state: &AppState,
    tenant: &Tenant,
    body: &CollectRequest,
) -> ApiResult<Result<CollectResponse, CollectFailure>> {
    let job_request = build_job_request(body)?;
    let (job_id, extracted) = match run_page(state, tenant, (&job_request, COLLECT_TIMEOUT)).await?
    {
        Ok(found) => found,
        Err(failure) => return Ok(Err(failure)),
    };
    let rows = match parse_rows(body, &extracted) {
        Ok(rows) => rows,
        Err(err) => return Ok(Err(build_failure(job_id, err.to_string()))),
    };
    let saved = save_rows(state, tenant.id, rows).await?;
    start_image_copy(state.marketing.images.clone(), tenant.id);
    Ok(Ok(CollectResponse {
        source: body.source,
        query: body.query.trim().to_string(),
        job_id,
        shop: saved.shop,
        products: saved.products,
        ads: saved.ads,
    }))
}

fn read_extracted(job_id: Uuid, finished: Option<&Job>) -> Result<Value, String> {
    let Some(job) = finished else {
        return Err(format!(
            "Job {job_id} did not finish in time. Read it later with GET /api/v1/jobs/{job_id}."
        ));
    };
    if job.status != JobStatus::Completed {
        let reason = job.error.clone().unwrap_or_default();
        return Err(format!("Job {job_id} ended as {:?}: {reason}", job.status));
    }
    let result = job.result.clone().unwrap_or(Value::Null);
    if result.get("blocked").and_then(Value::as_bool) == Some(true) {
        return Err(format!(
            "The site blocked job {job_id}. Try again later or use a proxy."
        ));
    }
    Ok(result.get("extracted").cloned().unwrap_or(Value::Null))
}

async fn save_rows(state: &AppState, tenant_id: Uuid, rows: CollectedRows) -> ApiResult<SavedRows> {
    let repository = &state.marketing.repository;
    let mut saved = SavedRows::default();
    match rows {
        CollectedRows::Products(drafts) if !drafts.is_empty() => {
            validate_products(&drafts)?;
            for draft in &drafts {
                saved
                    .products
                    .push(repository.save_product(tenant_id, draft).await?);
            }
        }
        CollectedRows::Ads(drafts) if !drafts.is_empty() => {
            validate_ads(&drafts)?;
            for draft in &drafts {
                saved.ads.push(repository.save_ad(tenant_id, draft).await?);
            }
        }
        CollectedRows::Shop(draft, products) => {
            let shop = state.marketing.shops.save_shop(tenant_id, &draft).await?;
            return save_shop_products(state, shop, &products).await;
        }
        _ => {}
    }
    Ok(saved)
}

async fn save_shop_products(
    state: &AppState,
    shop: Shop,
    products: &[ProductDraft],
) -> ApiResult<SavedRows> {
    let shops = &state.marketing.shops;
    if !products.is_empty() {
        validate_products(products)?;
    }
    let mut saved_products = Vec::with_capacity(products.len());
    for product in products {
        saved_products.push(shops.save_shop_product(&shop, product).await?);
    }
    Ok(SavedRows {
        shop: Some(shop),
        products: saved_products,
        ads: Vec::new(),
    })
}

fn build_failure(job_id: Uuid, error: String) -> CollectFailure {
    tracing::warn!(%job_id, %error, "Collection failed.");
    CollectFailure { job_id, error }
}
