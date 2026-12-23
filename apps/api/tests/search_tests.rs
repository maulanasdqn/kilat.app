#[allow(dead_code)]
mod common;

use axum::body::Body;
use axum::http::header::CONTENT_TYPE;
use axum::http::{Request, StatusCode};
use axum::response::Response;
use axum::Router;
use tower::ServiceExt;

use common::{body_json, test_app_with_tenant, test_tenant};

const API_KEY: &str = "sk_test_key_123";

async fn fetch_answer(app: &Router, path: &str) -> Response {
    let request = Request::builder()
        .uri(format!("/api/v1{path}"))
        .header("x-api-key", API_KEY)
        .body(Body::empty())
        .expect("The test request did not build.");
    app.clone()
        .oneshot(request)
        .await
        .expect("The app did not answer.")
}

#[tokio::test]
async fn search_gives_four_groups() {
    let app = test_app_with_tenant(test_tenant());
    let answer = fetch_answer(&app, "/search?q=glow&limit=3").await;
    assert_eq!(answer.status(), StatusCode::OK);
    let body = body_json(answer.into_body()).await;
    assert_eq!(body["query"], "glow");
    for group in ["shops", "ads", "advertisers", "products"] {
        assert!(body[group].is_array(), "The group {group} is missing.");
    }
}

#[tokio::test]
async fn empty_search_gives_no_rows() {
    let app = test_app_with_tenant(test_tenant());
    let body = body_json(fetch_answer(&app, "/search?q=%20").await.into_body()).await;
    assert_eq!(body["shops"], serde_json::json!([]));
}

#[tokio::test]
async fn exports_give_csv() {
    let app = test_app_with_tenant(test_tenant());
    for path in [
        "/shops/export?sort=ads",
        "/ads/export?sort=running",
        "/advertisers/export",
        "/products/export",
    ] {
        let answer = fetch_answer(&app, path).await;
        assert_eq!(answer.status(), StatusCode::OK, "The path {path} failed.");
        let kind = answer
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|value| value.to_str().ok());
        assert_eq!(
            kind,
            Some("text/csv; charset=utf-8"),
            "The path {path} is not CSV."
        );
    }
}

#[tokio::test]
async fn lists_products_with_each_sort() {
    let app = test_app_with_tenant(test_tenant());
    for sort in ["sold", "newest", "price_high", "price_low"] {
        let path = format!("/products?sort={sort}&launched_within_days=30");
        assert_eq!(
            fetch_answer(&app, &path).await.status(),
            StatusCode::OK,
            "The sort {sort} failed."
        );
    }
    assert_eq!(
        fetch_answer(&app, "/products?sort=rank").await.status(),
        StatusCode::BAD_REQUEST
    );
}
