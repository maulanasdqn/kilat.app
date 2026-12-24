#[allow(dead_code)]
mod common;

use axum::body::{to_bytes, Body};
use axum::http::header::CONTENT_TYPE;
use axum::http::{Request, StatusCode};
use axum::response::Response;
use axum::routing::get;
use axum::Router;
use kilat_core::domain::media::build_image_key;
use serde_json::{json, Value};
use tower::ServiceExt;

use common::{read_json_body, test_app_with_tenant, test_tenant};

const API_KEY: &str = "sk_test_key_123";
const IMAGE_BYTES: &[u8] = b"fake png bytes";
const BODY_LIMIT: usize = 1024 * 1024;

fn build_request(method: &str, path: &str, body: String) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(format!("/api/v1{path}"))
        .header("x-api-key", API_KEY)
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(body))
        .expect("The test request did not build.")
}

async fn send(app: &Router, request: Request<Body>) -> Response {
    app.clone()
        .oneshot(request)
        .await
        .expect("The app did not answer.")
}

async fn start_image_server() -> String {
    let images = Router::new()
        .route(
            "/a.png",
            get(|| async { ([(CONTENT_TYPE, "image/png")], IMAGE_BYTES) }),
        )
        .route(
            "/page",
            get(|| async { ([(CONTENT_TYPE, "text/html")], "<html></html>") }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("The image server did not bind.");
    let address = listener
        .local_addr()
        .expect("The image server has no address.");
    tokio::spawn(async move { axum::serve(listener, images).await });
    format!("http://{address}")
}

async fn save_ad(app: &Router, image_url: &str) {
    let ads = json!([{ "source": "manual", "source_url": image_url, "title": "Promo", "image_url": image_url }]);
    let answer = send(app, build_request("POST", "/ads", ads.to_string())).await;
    assert_eq!(answer.status(), StatusCode::CREATED);
}

#[tokio::test]
async fn save_and_serve_images() {
    let app = test_app_with_tenant(test_tenant());
    let base = start_image_server().await;
    let image_url = format!("{base}/a.png");
    save_ad(&app, &image_url).await;
    save_ad(&app, &format!("{base}/page")).await;
    let answer = send(
        &app,
        build_request("POST", "/media/mirror?limit=10", String::new()),
    )
    .await;
    let report: Value = read_json_body(answer.into_body()).await;
    assert_eq!(report, json!({ "saved": 1, "failed": 1 }));
    let key = build_image_key(&image_url);
    let image = send(
        &app,
        build_request("GET", &format!("/media/{key}"), String::new()),
    )
    .await;
    assert_eq!(image.status(), StatusCode::OK);
    assert_eq!(image.headers()[CONTENT_TYPE], "image/png");
    let bytes = to_bytes(image.into_body(), BODY_LIMIT)
        .await
        .expect("The body did not read.");
    assert_eq!(&bytes[..], IMAGE_BYTES);
    let sizes = [
        ("small", StatusCode::OK),
        ("huge", StatusCode::BAD_REQUEST),
    ];
    for (size, status) in sizes {
        let path = format!("/media/{key}?size={size}");
        let answer = send(&app, build_request("GET", &path, String::new())).await;
        assert_eq!(answer.status(), status, "The size {size} is wrong.");
    }
    let again = send(&app, build_request("POST", "/media/mirror", String::new())).await;
    assert_eq!(
        read_json_body(again.into_body()).await,
        json!({ "saved": 0, "failed": 0 })
    );
}

#[tokio::test]
async fn reject_keys_outside_images() {
    let app = test_app_with_tenant(test_tenant());
    for key in ["videos/secret.mp4", "images/abc", "images/%2E%2E/x"] {
        let answer = send(
            &app,
            build_request("GET", &format!("/media/{key}"), String::new()),
        )
        .await;
        assert_eq!(
            answer.status(),
            StatusCode::NOT_FOUND,
            "The key {key} did not give 404."
        );
    }
}
