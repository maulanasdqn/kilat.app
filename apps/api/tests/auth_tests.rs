#[allow(dead_code)]
mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use tower::ServiceExt;

use common::{test_app, test_app_with_tenant, test_tenant};

#[tokio::test]
async fn reject_missing_api_key() {
    let app = test_app();
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/jobs")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn reject_invalid_api_key() {
    let app = test_app();
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/jobs")
                .header("x-api-key", "sk_nonexistent")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn reject_inactive_tenant() {
    let mut tenant = test_tenant();
    tenant.active = false;

    let app = test_app_with_tenant(tenant.clone());
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/jobs")
                .header("x-api-key", &tenant.api_key)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}
