#[allow(dead_code)]
mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use serde_json::{json, Value};
use tower::ServiceExt;

use common::{read_json_body, test_app_with_tenant, test_tenant};

const API_KEY: &str = "sk_test_key_123";
const SAMPLE: &str = include_str!("../../ui/src/api/samples/product_page.json");

fn list_fields(answer: &Value) -> Vec<&String> {
    let fields = answer.as_object().expect("The answer has no fields.");
    fields.keys().collect()
}

async fn send_request(
    app: &Router,
    (method, path): (&str, &str),
    body: Value,
) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(format!("/api/v1{path}"))
        .header("x-api-key", API_KEY)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .expect("The test request did not build.");
    let response = app.clone().oneshot(request).await;
    let response = response.expect("The app did not answer.");
    (
        response.status(),
        read_json_body(response.into_body()).await,
    )
}

async fn create_product(app: &Router) -> String {
    let products = json!([{ "source": "shopify", "source_url": "https://harbor.example/products/mug",
        "title": "Mug", "price": 6000, "currency": "USD", "sold_count": 40 }]);
    let (status, saved) = send_request(app, ("POST", "/products"), products).await;
    assert_eq!(status, StatusCode::CREATED);
    let ads = json!([
        { "source": "meta_ads", "source_url": "https://ads.example/1", "title": "One",
          "landing_url": "https://harbor.example/products/mug?ref=ad" },
        { "source": "meta_ads", "source_url": "https://ads.example/2", "title": "Two",
          "landing_url": "https://harbor.example/products/bowl" },
    ]);
    let (status, _) = send_request(app, ("POST", "/ads"), ads).await;
    assert_eq!(status, StatusCode::CREATED);
    saved[0]["id"].as_str().expect("No product id.").to_string()
}

#[tokio::test]
async fn count_ads_of_product() {
    let app = test_app_with_tenant(test_tenant());
    let id = create_product(&app).await;
    let (status, page) = send_request(&app, ("GET", &format!("/products/{id}")), Value::Null).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        (&page["title"], &page["ad_count"]),
        (&json!("Mug"), &json!(1))
    );
    assert_eq!(page["old_price"], Value::Null);
    assert_eq!(page["recent_sales"], Value::Null);
    let sample: Value = serde_json::from_str(SAMPLE).expect("The sample is not JSON.");
    assert_eq!(list_fields(&page), list_fields(&sample));
    let path = format!("/ads?product={id}");
    let (_, list) = send_request(&app, ("GET", &path), Value::Null).await;
    assert_eq!(list["meta"]["total"], page["ad_count"]);
    assert_eq!(list["data"][0]["title"], "One");
}

#[tokio::test]
async fn show_product_of_ad() {
    let app = test_app_with_tenant(test_tenant());
    create_product(&app).await;
    let (_, list) = send_request(&app, ("GET", "/ads"), Value::Null).await;
    let ads = list["data"].as_array().expect("The list is missing.");
    for (title, expected) in [("One", json!("Mug")), ("Two", Value::Null)] {
        let ad = ads.iter().find(|ad| ad["title"] == title);
        let id = ad
            .and_then(|ad| ad["id"].as_str())
            .expect("The list does not hold the ad.");
        let (status, page) = send_request(&app, ("GET", &format!("/ads/{id}")), Value::Null).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(page["product"]["title"], expected);
    }
}

#[tokio::test]
async fn reject_unknown_product() {
    let app = test_app_with_tenant(test_tenant());
    let id = "9b2f8f0e-6a0b-4a53-9f5f-0d5a3b7c1e11";
    for path in [format!("/products/{id}"), format!("/ads?product={id}")] {
        let (status, _) = send_request(&app, ("GET", &path), Value::Null).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
    }
}

#[tokio::test]
async fn list_product_currencies() {
    let app = test_app_with_tenant(test_tenant());
    create_product(&app).await;
    let (status, codes) = send_request(&app, ("GET", "/products/currencies"), Value::Null).await;
    assert_eq!((status, codes), (StatusCode::OK, json!(["USD"])));
    let path = "/products?sort=price_high&currency=idr";
    let (_, page) = send_request(&app, ("GET", path), Value::Null).await;
    assert_eq!(page["meta"]["total"], 0);
}
