#[allow(dead_code)]
mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use tower::ServiceExt;
use uuid::Uuid;

use common::{test_app_with_tenant, test_tenant};

const API_KEY: &str = "sk_test_key_123";

async fn fetch_status(app: &Router, path: &str) -> StatusCode {
    let request = Request::builder()
        .uri(format!("/api/v1{path}"))
        .header("x-api-key", API_KEY)
        .body(Body::empty())
        .expect("The test request did not build.");
    let response = app
        .clone()
        .oneshot(request)
        .await
        .expect("The app did not answer.");
    response.status()
}

#[tokio::test]
async fn lists_shops_with_each_sort() {
    let app = test_app_with_tenant(test_tenant());
    for sort in ["recent", "products", "launches", "growth"] {
        let status = fetch_status(&app, &format!("/shops?sort={sort}&country=us&q=glow")).await;
        assert_eq!(status, StatusCode::OK, "The sort {sort} failed.");
    }
    assert_eq!(
        fetch_status(&app, "/shops?sort=revenue").await,
        StatusCode::BAD_REQUEST
    );
}

#[tokio::test]
async fn answers_not_found_for_unknown_shop() {
    let app = test_app_with_tenant(test_tenant());
    let id = Uuid::new_v4();
    for path in ["", "/history", "/products?sort=newest"] {
        let status = fetch_status(&app, &format!("/shops/{id}{path}")).await;
        assert_eq!(
            status,
            StatusCode::NOT_FOUND,
            "The path {path} did not give 404."
        );
    }
}

#[tokio::test]
async fn lists_tracked_domains_as_text() {
    let app = test_app_with_tenant(test_tenant());
    assert_eq!(
        fetch_status(&app, "/shops/tracked/domains").await,
        StatusCode::OK
    );
    let filtered = "/shops?tracked=true&niche=Serum&opened_within_days=365&sort=newest";
    assert_eq!(fetch_status(&app, filtered).await, StatusCode::OK);
    assert_eq!(fetch_status(&app, "/shops?sort=ads").await, StatusCode::OK);
}
