#[allow(dead_code)]
mod common;

use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::Request;
use axum::Router;
use common::{
    build_job_app, build_marketing_state, read_json_body, test_tenant, MockJobRepository,
    MockTenantRepository,
};
use kilat_core::adapter::memory::MemoryMailer;
use serde_json::{json, Value};
use tower::ServiceExt;

const STEPS: usize = 40;

fn build_world(jobs: MockJobRepository) -> Router {
    let accounts = common::account_world::build_accounts(Arc::new(MemoryMailer::default()), None);
    let tenants = Arc::new(MockTenantRepository::with_tenant(test_tenant()));
    build_job_app(jobs, (tenants, build_marketing_state(), accounts))
}

async fn send(app: &Router, (method, path): (&str, &str), body: Value) -> Value {
    let request = Request::builder()
        .method(method)
        .uri(format!("/api/v1{path}"))
        .header("x-api-key", "sk_test_key_123")
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .expect("The request is not valid.");
    let response = app.clone().oneshot(request).await;
    let response = response.expect("The app did not answer.");
    let has_body = response.status() != 204;
    if has_body {
        return read_json_body(response.into_body()).await;
    }
    Value::Null
}

async fn start_brand(app: &Router) {
    let countries = json!({ "countries": ["US"] });
    send(app, ("PUT", "/brand/countries"), countries).await;
    let told = json!({ "name": "Northbeam", "offer": "Coffee beans" });
    send(app, ("POST", "/brand/told"), told).await;
}

#[tokio::test]
async fn find_new_brand_ads() {
    let ads = json!([
        { "id": "1", "brand": "Harbor Roast", "title": "Fresh coffee beans", "body": "Coffee beans" },
        { "id": "2", "brand": "Harbor Roast", "title": "Coffee beans gift", "body": "Coffee beans in a box" },
        { "id": "3", "brand": "Mill Lane", "title": "Coffee beans", "body": "Coffee beans" },
    ]);
    let app = build_world(MockJobRepository::build_finished(json!({ "script": ads })));
    start_brand(&app).await;
    let mut page = Value::Null;
    for _ in 0..STEPS {
        tokio::time::sleep(Duration::from_millis(50)).await;
        page = send(&app, ("GET", "/brand/ads"), Value::Null).await;
        if page["total"] == 3 {
            break;
        }
    }
    assert_eq!(page["total"], 3, "{page}");
    assert_eq!(page["items"][0]["ad"]["countries"], json!(["US"]));
    let rivals = send(&app, ("GET", "/brand/rivals"), Value::Null).await;
    assert_eq!(rivals[0]["product_type"], "Coffee beans");
    let counts: i64 = rivals.as_array().map_or(0, |rows| {
        rows.iter().filter_map(|row| row["ad_count"].as_i64()).sum()
    });
    assert_eq!(counts, 3);
}

#[tokio::test]
async fn show_search_that_runs() {
    let app = build_world(MockJobRepository::new());
    assert_eq!(
        send(&app, ("GET", "/brand/search"), Value::Null).await,
        Value::Null
    );
    start_brand(&app).await;
    let search = send(&app, ("GET", "/brand/search"), Value::Null).await;
    assert_eq!(search["product_type"], "Coffee beans");
    assert_eq!(search["country"]["name"], "United States");
    assert_eq!(search["is_running"], true);
}

#[tokio::test]
async fn find_brand_by_address() {
    let app = build_world(MockJobRepository::new());
    let ads = json!([{ "source": "meta_ads", "source_url": "https://a.example/1", "title": "Beans",
        "brand": "Harbor Roast", "landing_url": "https://www.harbor.example/beans" }]);
    send(&app, ("POST", "/ads"), ads).await;
    for address in ["https://harbor.example/", "mill-lane.example", "Pine"] {
        send(
            &app,
            ("POST", "/brands/followed"),
            json!({ "brand": address }),
        )
        .await;
    }
    let rows = send(&app, ("GET", "/brands/followed"), Value::Null).await;
    let rows = rows.as_array().cloned().unwrap_or_default();
    let mut names: Vec<_> = rows
        .iter()
        .filter_map(|row| row["brand"].as_str())
        .collect();
    names.sort_unstable();
    assert_eq!(names, ["Harbor Roast", "Mill Lane", "Pine"]);
}
