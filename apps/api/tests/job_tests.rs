#[allow(dead_code)]
mod common;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use tower::ServiceExt;
use uuid::Uuid;

use common::{
    read_json_body, test_app_with_tenant, test_tenant, MockCarrierApi, MockJobQueue,
    MockJobRepository, MockResponseCache, MockUsageRepository,
};
use kilat_api::http::{build_router, AppState, ProxyConfig};
use kilat_core::infrastructure::metrics::MetricsCollector;

fn build_stateful_app(
    tenant: kilat_core::domain::entity::Tenant,
) -> (axum::Router, Arc<MockJobRepository>) {
    let tenant_repo = Arc::new(common::MockTenantRepository::with_tenant(tenant));
    let job_repo = Arc::new(MockJobRepository::new());
    let queue = Arc::new(MockJobQueue::new());
    let scrape_service = Arc::new(common::MockScrapeService {
        job_repo: job_repo.clone(),
        queue: queue.clone(),
    });
    let state = Arc::new(AppState {
        tenant_repo,
        job_repo: job_repo.clone(),
        usage_repo: Arc::new(MockUsageRepository),
        queue: queue.clone(),
        rate_limiter: queue,
        carrier_client: Arc::new(MockCarrierApi),
        scrape_service,
        response_cache: Arc::new(MockResponseCache),
        proxy_config: ProxyConfig {
            proxy_host: "localhost".into(),
            proxy_port: 1080,
            proxy_pass: "test_pass".into(),
        },
        admin_key: "admin_test_key".into(),
        metrics: Arc::new(MetricsCollector::new()),
        marketing: common::build_marketing_state(),
        accounts: common::account_world::build_accounts(Arc::default(), None),
    });
    (build_router(state), job_repo)
}

#[tokio::test]
async fn list_jobs_empty() {
    let tenant = test_tenant();
    let api_key = tenant.api_key.clone();
    let app = test_app_with_tenant(tenant);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/jobs")
                .header("x-api-key", &api_key)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = read_json_body(response.into_body()).await;
    assert_eq!(body["data"].as_array().unwrap().len(), 0);
    assert_eq!(body["pagination"]["page"], 1);
    assert_eq!(body["pagination"]["total"], 0);
}

#[tokio::test]
async fn reject_unknown_job_id() {
    let tenant = test_tenant();
    let api_key = tenant.api_key.clone();
    let app = test_app_with_tenant(tenant);

    let fake_id = Uuid::new_v4();
    let response = app
        .oneshot(
            Request::builder()
                .uri(format!("/api/v1/jobs/{fake_id}"))
                .header("x-api-key", &api_key)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

async fn send_request(app: &Router, request: Request<Body>) -> (StatusCode, serde_json::Value) {
    let response = app
        .clone()
        .oneshot(request)
        .await
        .expect("The app did not answer.");
    let status = response.status();
    (status, read_json_body(response.into_body()).await)
}

#[tokio::test]
async fn create_job_and_list() {
    let tenant = test_tenant();
    let api_key = tenant.api_key.clone();
    let tenant_id = tenant.id;
    let (app, _job_repo) = build_stateful_app(tenant);
    let create = Request::builder()
        .method("POST")
        .uri("/api/v1/jobs")
        .header("x-api-key", &api_key)
        .header("content-type", "application/json")
        .body(Body::from(
            r#"{"url": "https://example.com", "extract": [".title"]}"#,
        ))
        .expect("The create request did not build.");
    let (status, body) = send_request(&app, create).await;
    assert_eq!(status, StatusCode::CREATED);
    let job_id = body["id"].as_str().expect("The new job has no id.");
    assert_eq!(body["status"], "pending");
    assert_eq!(body["tenant_id"], tenant_id.to_string());
    let list = Request::builder()
        .uri("/api/v1/jobs")
        .header("x-api-key", &api_key)
        .body(Body::empty())
        .expect("The list request did not build.");
    let (status, page) = send_request(&app, list).await;
    assert_eq!(status, StatusCode::OK);
    let rows = page["data"].as_array().expect("The job list has no data.");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["id"].as_str(), Some(job_id));
    assert_eq!(page["pagination"]["total"], 1);
}

#[tokio::test]
async fn reject_empty_job_url() {
    let tenant = test_tenant();
    let api_key = tenant.api_key.clone();
    let app = test_app_with_tenant(tenant);

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/jobs")
                .header("x-api-key", &api_key)
                .header("content-type", "application/json")
                .body(Body::from(r#"{"url": ""}"#))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn cancel_pending_job() {
    let tenant = test_tenant();
    let api_key = tenant.api_key.clone();
    let (app, _job_repo) = build_stateful_app(tenant);

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/jobs")
                .header("x-api-key", &api_key)
                .header("content-type", "application/json")
                .body(Body::from(r#"{"url": "https://example.com"}"#))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::CREATED);
    let body = read_json_body(response.into_body()).await;
    let job_id = body["id"].as_str().unwrap();

    let response = app
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri(format!("/api/v1/jobs/{job_id}"))
                .header("x-api-key", &api_key)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = read_json_body(response.into_body()).await;
    assert_eq!(body["cancelled"], true);
}
