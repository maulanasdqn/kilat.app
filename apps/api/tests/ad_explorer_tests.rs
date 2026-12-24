#[allow(dead_code)]
mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use tower::ServiceExt;

use common::{read_json_body, test_app_with_tenant, test_tenant};

const API_KEY: &str = "sk_test_key_123";

async fn send_request(app: &Router, method: &str, path: &str, body: String) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(format!("/api/v1{path}"))
        .header("x-api-key", API_KEY)
        .header("content-type", "application/json")
        .body(Body::from(body))
        .expect("The test request did not build.");
    let response = app
        .clone()
        .oneshot(request)
        .await
        .expect("The app did not answer.");
    (
        response.status(),
        read_json_body(response.into_body()).await,
    )
}

async fn create_ads(app: &Router) {
    let ads = json!([
        { "source": "meta_ads", "source_url": "https://a.example/1", "title": "One", "brand": "Glow",
          "landing_url": "https://www.glow.com/p", "video_url": "https://v.example/1.mp4" },
        { "source": "meta_ads", "source_url": "https://a.example/2", "title": "Two", "brand": "Glow" },
    ]);
    let (status, _) = send_request(app, "POST", "/ads", ads.to_string()).await;
    assert_eq!(status, StatusCode::CREATED);
}

#[tokio::test]
async fn filter_ads_media_domain() {
    let app = test_app_with_tenant(test_tenant());
    create_ads(&app).await;
    let (status, videos) =
        send_request(&app, "GET", "/ads?media=video&sort=running", String::new()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(videos["pagination"]["total"], 1);
    assert_eq!(videos["data"][0]["landing_domain"], "glow.com");
    let (_, by_domain) = send_request(&app, "GET", "/ads?domain=GLOW.com", String::new()).await;
    assert_eq!(by_domain["pagination"]["total"], 1);
}

#[tokio::test]
async fn list_advertisers_with_counts() {
    let app = test_app_with_tenant(test_tenant());
    create_ads(&app).await;
    let (status, page) = send_request(&app, "GET", "/advertisers?sort=ads", String::new()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["data"][0]["brand"], "Glow");
    assert_eq!(page["data"][0]["ad_count"], 2);
    assert_eq!(page["data"][0]["video_count"], 1);
}

#[tokio::test]
async fn finds_one_ad_and_its_brand() {
    let app = test_app_with_tenant(test_tenant());
    create_ads(&app).await;
    let (_, by_brand) = send_request(&app, "GET", "/ads?brand=Glow", String::new()).await;
    assert_eq!(by_brand["pagination"]["total"], 2);
    let (_, other) = send_request(&app, "GET", "/ads?brand=glo", String::new()).await;
    assert_eq!(other["pagination"]["total"], 0);
    let id = by_brand["data"][0]["id"].as_str().unwrap_or_default();
    let (status, ad) = send_request(&app, "GET", &format!("/ads/{id}"), String::new()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(ad["brand"], "Glow");
    assert!(ad["technique"].is_null());
    let missing = "/ads/00000000-0000-4000-8000-000000000001";
    let (status, _) = send_request(&app, "GET", missing, String::new()).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn long_filter_drops_ads_without_a_start() {
    let app = test_app_with_tenant(test_tenant());
    create_ads(&app).await;
    let (status, page) = send_request(&app, "GET", "/ads?min_days=30", String::new()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["pagination"]["total"], 0);
}
