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
const WORDS: &str = "Fresh beans each morning";

async fn send_call(app: &Router, (method, path): (&str, &str), body: Value) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(format!("/api/v1{path}"))
        .header("x-api-key", API_KEY)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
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

fn build_ad(number: u8, body: &str) -> Value {
    json!({ "source": "meta_ads", "source_url": format!("https://a.example/{number}"),
        "title": "Roast", "brand": "Harbor", "body": body })
}

async fn create_version_ads(app: &Router) -> Vec<String> {
    let ads = json!([
        build_ad(1, WORDS),
        build_ad(2, WORDS),
        build_ad(3, WORDS),
        build_ad(4, "Other")
    ]);
    let (status, _) = send_call(app, ("POST", "/ads"), ads).await;
    assert_eq!(status, StatusCode::CREATED);
    let (_, list) = send_call(app, ("GET", "/ads?min_days=0&per_page=50"), Value::Null).await;
    let rows = list["data"].as_array().expect("The ad list has no data.");
    let card = rows
        .iter()
        .find(|row| row["body"] == WORDS)
        .expect("No card has the words.");
    let path = format!("/ads/{}/versions", card["id"].as_str().unwrap_or_default());
    let (_, versions) = send_call(app, ("GET", &path), Value::Null).await;
    let versions = versions.as_array().expect("The versions are not a list.");
    versions
        .iter()
        .map(|ad| ad["id"].as_str().unwrap_or_default().to_string())
        .collect()
}

#[tokio::test]
async fn save_all_ad_versions() {
    let app = test_app_with_tenant(test_tenant());
    let ids = create_version_ads(&app).await;
    assert_eq!(ids.len(), 3);
    let first = json!({ "kind": "ad", "target_id": ids[0], "title": "Harbor" });
    let (status, _) = send_call(&app, ("POST", "/bookmarks"), first).await;
    assert_eq!(status, StatusCode::OK);
    let path = format!("/ads/{}/versions/bookmarks", ids[1]);
    let (status, saved) = send_call(&app, ("POST", &path), Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(saved["folder"]["name"], "My ideas");
    assert_eq!(saved["saved_before"], 1);
    let bookmarks = saved["bookmarks"]
        .as_array()
        .expect("No bookmarks came back.");
    let mut targets: Vec<&str> = bookmarks
        .iter()
        .filter_map(|row| row["target_id"].as_str())
        .collect();
    targets.sort_unstable();
    let mut expected = vec![ids[1].as_str(), ids[2].as_str()];
    expected.sort_unstable();
    assert_eq!(targets, expected);
    let (_, again) = send_call(&app, ("POST", &path), Value::Null).await;
    assert_eq!(again["saved_before"], 3);
    assert_eq!(again["bookmarks"], json!([]));
}

#[tokio::test]
async fn reject_unknown_ad_versions() {
    let app = test_app_with_tenant(test_tenant());
    let path = format!("/ads/{}/versions/bookmarks", Uuid::new_v4());
    let (status, _) = send_call(&app, ("POST", &path), Value::Null).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
