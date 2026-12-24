#[allow(dead_code)]
mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use tower::ServiceExt;

use common::test_app;

#[tokio::test]
async fn set_new_request_id() {
    let app = test_app();
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let request_id = response.headers().get("x-request-id");
    assert!(request_id.is_some(), "response must include x-request-id");
    let id_text = request_id.unwrap().to_str().unwrap();
    assert!(
        uuid::Uuid::parse_str(id_text).is_ok(),
        "x-request-id should be a valid UUID, got: {id_text}"
    );
}

#[tokio::test]
async fn copy_given_request_id() {
    let app = test_app();
    let custom_id = "my-custom-request-id-12345";
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/health")
                .header("x-request-id", custom_id)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let returned_id = response
        .headers()
        .get("x-request-id")
        .unwrap()
        .to_str()
        .unwrap();
    assert_eq!(returned_id, custom_id);
}
