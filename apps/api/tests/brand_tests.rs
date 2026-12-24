#[allow(dead_code)]
mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use tower::ServiceExt;

use common::{body_json, test_app_with_tenant, test_tenant};

async fn send_request(app: &Router, method: &str, path: &str, body: Value) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(format!("/api/v1{path}"))
        .header("x-api-key", "sk_test_key_123")
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .expect("The test request did not build.");
    let response = app.clone().oneshot(request).await;
    let response = response.expect("The app did not answer.");
    (response.status(), body_json(response.into_body()).await)
}

#[tokio::test]
async fn saves_the_countries_of_a_brand() {
    let app = test_app_with_tenant(test_tenant());
    let (_, empty) = send_request(&app, "GET", "/brand", Value::Null).await;
    assert_eq!(empty["countries"], json!([]));
    let body = json!({ "countries": ["us", "DE"] });
    let (status, _) = send_request(&app, "PUT", "/brand/countries", body).await;
    assert_eq!(status, StatusCode::OK);
    let (_, saved) = send_request(&app, "GET", "/brand", Value::Null).await;
    assert_eq!(saved["countries"][0]["name"], "United States");
    assert_eq!(saved["countries"][1]["code"], "DE");
    let body = json!({ "countries": ["EU"] });
    let (status, _) = send_request(&app, "PUT", "/brand/countries", body).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn hides_ads_and_products_of_other_countries() {
    let app = test_app_with_tenant(test_tenant());
    let ads = json!([
        { "source": "meta_ads", "source_url": "https://a.example/1", "title": "One", "countries": ["US"] },
        { "source": "meta_ads", "source_url": "https://a.example/2", "title": "Two", "countries": ["ID"] },
    ]);
    send_request(&app, "POST", "/ads", ads).await;
    let products = json!([
        { "source": "tokopedia", "source_url": "https://t.example/1", "title": "One", "currency": "IDR" },
        { "source": "shopify", "source_url": "https://s.example/1", "title": "One", "currency": "USD" },
    ]);
    send_request(&app, "POST", "/products", products).await;
    for (path, total) in [
        ("/ads", 2),
        ("/ads?country=US", 1),
        ("/ads?country=US,ID", 2),
        ("/products?country=US", 1),
        ("/products?country=ID", 2),
    ] {
        let (_, page) = send_request(&app, "GET", path, Value::Null).await;
        assert_eq!(page["pagination"]["total"], total, "{path}");
    }
    let (_, codes) =
        send_request(&app, "GET", "/products/currencies?country=US", Value::Null).await;
    assert_eq!(codes, json!(["USD"]));
    let (_, found) = send_request(&app, "GET", "/search?q=one&country=DE", Value::Null).await;
    assert_eq!(found["ads"], json!([]));
    let (status, _) = send_request(&app, "GET", "/ads?country=XX", Value::Null).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}
