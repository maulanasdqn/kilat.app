#[allow(dead_code)]
mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use common::job_world::JobWorld;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;

async fn list_titles(world: &JobWorld, path: &str) -> Vec<Value> {
    let (status, page) = world.send(("GET", path), Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    let rows = page["data"].as_array().cloned().unwrap_or_default();
    rows.into_iter().map(|row| row["title"].clone()).collect()
}

#[tokio::test]
async fn list_brand_products() {
    let app = JobWorld::build();
    let rows = [("litter", "Litter box"), ("beans", "Whole bean coffee")];
    let rows = rows.map(|(id, title)| {
        json!({ "source": "shopify", "source_url": format!("https://a.example/products/{id}"),
            "title": title, "price": 2000, "currency": "USD" })
    });
    let (status, _) = app.send(("POST", "/products"), json!(rows)).await;
    assert_eq!(status, StatusCode::CREATED);
    let path = "/products?for_brand=true";
    assert_eq!(list_titles(&app, path).await.len(), 2);
    let told = json!({ "name": "Northbeam", "offer": "Coffee beans" });
    app.send(("POST", "/brand/told"), told).await;
    assert_eq!(list_titles(&app, path).await, ["Whole bean coffee"]);
    assert_eq!(list_titles(&app, "/products").await.len(), 2);
}

async fn read_domains(world: &JobWorld) -> String {
    let request = Request::builder()
        .uri("/api/v1/shops/tracked/domains")
        .header("x-api-key", "sk_test_key_123")
        .body(Body::empty())
        .expect("The request is not valid.");
    let response = world.app.clone().oneshot(request).await;
    let body = response.expect("The app did not answer.").into_body();
    let bytes = body.collect().await.expect("The body is not there.");
    String::from_utf8_lossy(&bytes.to_bytes()).into_owned()
}

#[tokio::test]
async fn read_followed_name_shop() {
    let app = JobWorld::build();
    app.save_shop(json!({ "source": "shopify", "domain": "harbor.example",
        "name": "Harbor Roast", "currency": "USD" }))
        .await;
    let other = json!([{ "source": "shopify", "source_url": "https://a.example/products/box",
        "title": "Litter box", "price": 2000, "currency": "USD" }]);
    app.send(("POST", "/products"), other).await;
    let path = "/products?for_brand=true";
    assert_eq!(list_titles(&app, path).await, ["Litter box"]);
    let countries = json!({ "countries": ["US"] });
    app.send(("PUT", "/brand/countries"), countries).await;
    assert_eq!(read_domains(&app).await, "");
    let follow = json!({ "brand": "harbor roast " });
    app.send(("POST", "/brands/followed"), follow).await;
    assert!(list_titles(&app, path).await.is_empty());
    assert_eq!(read_domains(&app).await, "harbor.example");
}
