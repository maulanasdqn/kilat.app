#[allow(dead_code)]
mod common;

use axum::http::StatusCode;
use common::job_world::JobWorld;
use serde_json::{json, Value};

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
