#[allow(dead_code)]
mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use chrono::{Duration, Utc};
use common::{read_json_body, test_app_with_tenant, test_tenant};
use serde_json::{json, Value};
use tower::ServiceExt;

async fn send(app: &Router, (method, path): (&str, &str), body: Value) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(format!("/api/v1{path}"))
        .header("x-api-key", "sk_test_key_123")
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .expect("The request is not valid.");
    let response = app
        .clone()
        .oneshot(request)
        .await
        .expect("The test found no answer. Check the test setup.");
    let status = response.status();
    if status == StatusCode::NO_CONTENT {
        return (status, Value::Null);
    }
    (status, read_json_body(response.into_body()).await)
}

async fn save_ads(app: &Router) {
    let ads: Vec<Value> = [
        ("Harbor", "Whole bean coffee"),
        ("Pine", "Fresh coffee beans"),
        ("Northbeam", "Coffee beans from us"),
        ("Lounge", "The softest bean bag chair"),
    ]
    .iter()
    .map(|(brand, body)| {
        json!({ "source": "meta_ads", "source_url": format!("https://a.example/{brand}"),
            "title": brand, "brand": brand, "body": body })
    })
    .collect();
    let (status, _) = send(app, ("POST", "/ads"), json!(ads)).await;
    assert!(status.is_success());
}

async fn assert_week_news(app: &Router) {
    let started = Utc::now() - Duration::days(2);
    let ad = json!([{ "source": "meta_ads", "source_url": "https://a.example/new",
        "title": "Gift box", "brand": "Pine", "started_at": started }]);
    let (status, _) = send(app, ("POST", "/ads"), ad).await;
    assert!(status.is_success());
    let (_, week) = send(app, ("GET", "/brand/week"), Value::Null).await;
    let news = &week["brands"]["rows"];
    assert_eq!(
        (&news[0]["brand"], &news[0]["ad_count"]),
        (&json!("Pine"), &json!(1))
    );
    assert_eq!(news.as_array().map(Vec::len), Some(1));
}

#[tokio::test]
async fn find_ads_from_sentence() {
    let app = test_app_with_tenant(test_tenant());
    save_ads(&app).await;
    let told = json!({ "name": "Northbeam", "offer": "Coffee beans for people at home" });
    let (_, brand) = send(&app, ("POST", "/brand/told"), told).await;
    assert_eq!(
        (&brand["step"], &brand["name"]),
        (&json!("check"), &json!("Northbeam"))
    );
    assert_eq!(brand["product_types"], json!(["Coffee beans"]));
    let (_, rivals) = send(&app, ("GET", "/brand/rivals"), Value::Null).await;
    assert_eq!(rivals.as_array().map(Vec::len), Some(2));
    let follow = json!({ "brand": "Pine" });
    send(&app, ("POST", "/brands/followed"), follow).await;
    let (_, page) = send(&app, ("GET", "/brand/ads"), Value::Null).await;
    assert_eq!(page["total"], 2);
    assert_eq!(
        page["items"][0]["reason"],
        json!({ "kind": "follows", "name": "Pine" })
    );
    assert_eq!(
        page["items"][1]["reason"],
        json!({ "kind": "sells", "name": "Coffee beans" })
    );
    assert_week_news(&app).await;
    let hide = json!({ "ad_id": page["items"][0]["ad"]["id"] });
    let (status, _) = send(&app, ("POST", "/brand/hidden"), hide).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, page) = send(&app, ("GET", "/brand/ads"), Value::Null).await;
    assert_eq!(page["total"], 1);
}

#[tokio::test]
async fn find_missing_brand_field() {
    let app = test_app_with_tenant(test_tenant());
    let told = json!({ "name": "Northbeam", "offer": "  " });
    let (status, _) = send(&app, ("POST", "/brand/told"), told).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let brand = json!({ "step": "rivals", "name": "Northbeam", "offer": "Honey" });
    let (status, answer) = send(&app, ("PUT", "/brand"), brand).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(answer["error"], "Pick the type of product that you sell.");
    let brand = json!({ "step": "check", "name": "Northbeam" });
    let (status, _) = send(&app, ("PUT", "/brand"), brand).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn reject_private_site_address() {
    let app = test_app_with_tenant(test_tenant());
    let (status, answer) = send(&app, ("POST", "/brand/site"), json!({ "address": "shop" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{answer}");
    let (_, brand) = send(&app, ("GET", "/brand"), Value::Null).await;
    assert_eq!(brand["step"], "start");
}
