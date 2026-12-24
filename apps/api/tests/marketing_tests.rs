#[allow(dead_code)]
mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use tower::ServiceExt;
use uuid::Uuid;

use common::{read_json_body, test_app_with_tenant, test_tenant};

const API_KEY: &str = "sk_test_key_123";

fn build_request(method: &str, path: &str, body: &str) -> Request<Body> {
    let content_type = if path.ends_with("/csv") {
        "text/csv"
    } else {
        "application/json"
    };
    Request::builder()
        .method(method)
        .uri(format!("/api/v1{path}"))
        .header("x-api-key", API_KEY)
        .header("content-type", content_type)
        .body(Body::from(body.to_string()))
        .unwrap()
}

async fn send(app: &Router, request: Request<Body>) -> (StatusCode, Value) {
    let response = app.clone().oneshot(request).await.unwrap();
    (
        response.status(),
        read_json_body(response.into_body()).await,
    )
}

async fn import_inputs(app: &Router) -> (Value, Value) {
    let products = "source,source_url,title,price,currency,sold_count,rating,shop_name,image_url,description\nmanual,https://example.com/p,Serum,79000,IDR,10,,,,";
    let (status, products) = send(app, build_request("POST", "/products/csv", products)).await;
    assert_eq!(status, StatusCode::CREATED);
    let ads =
        json!([{ "source": "manual", "source_url": "https://example.com/a", "title": "Promo" }]);
    let (status, ads) = send(app, build_request("POST", "/ads", &ads.to_string())).await;
    assert_eq!(status, StatusCode::CREATED);
    let path = format!("/ads/{}/technique", ads[0]["id"].as_str().unwrap());
    let (status, technique) = send(app, build_request("POST", &path, "")).await;
    assert_eq!(status, StatusCode::CREATED);
    (products[0]["id"].clone(), technique["id"].clone())
}

#[tokio::test]
async fn create_videos_until_limit() {
    let app = test_app_with_tenant(test_tenant());
    let (product_id, technique_id) = import_inputs(&app).await;
    let body = json!({ "product_id": product_id, "technique_id": technique_id }).to_string();

    let (status, video) = send(&app, build_request("POST", "/videos", &body)).await;
    assert_eq!(status, StatusCode::ACCEPTED);
    assert_eq!(video["status"], "pending");
    let (status, _) = send(&app, build_request("POST", "/videos", &body)).await;
    assert_eq!(status, StatusCode::PAYMENT_REQUIRED);

    let path = format!("/videos/{}/file", video["id"].as_str().unwrap());
    assert_eq!(
        send(&app, build_request("GET", &path, "")).await.0,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn reject_unknown_video_product() {
    let app = test_app_with_tenant(test_tenant());
    let (_, technique_id) = import_inputs(&app).await;
    let body = json!({ "product_id": Uuid::new_v4(), "technique_id": technique_id });
    let (status, _) = send(&app, build_request("POST", "/videos", &body.to_string())).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn reject_invalid_import_row() {
    let app = test_app_with_tenant(test_tenant());
    let ads = json!([{ "source": "manual", "source_url": "file:///etc/passwd", "title": "a" }]);
    let (status, reply) = send(&app, build_request("POST", "/ads", &ads.to_string())).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(reply["error"].as_str().unwrap().contains("Row 1"));
}

#[tokio::test]
async fn reject_missing_marketing_key() {
    let app = test_app_with_tenant(test_tenant());
    let request = Request::get("/api/v1/videos").body(Body::empty()).unwrap();
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}
