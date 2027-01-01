#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::post_world::PostWorld;
use kilat_core::domain::marketing::ProductDraft;
use kilat_core::domain::source_search::{SearchOutcome, SearchState};
use serde_json::{json, Value};

const DOMAIN: &str = "late.example";

async fn build_late_world() -> PostWorld {
    let world = PostWorld::build().await;
    let site = json!({ "script": {
        "name": "Northbeam", "description": "Fresh coffee beans", "language": "en",
        "texts": ["Brew better coffee at home"],
        "products": [{ "title": "Whole bean coffee", "type": null }]
    }});
    let jobs = &world.accounts.jobs;
    *jobs.extracted.lock().unwrap() = Some(site);
    jobs.jobs.lock().unwrap().clear();
    let address = json!({ "address": DOMAIN });
    let answer = world.send((Method::POST, "/brand/site"), address).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
    *jobs.extracted.lock().unwrap() = None;
    world
}

async fn start_post(world: &PostWorld) -> Value {
    let body = json!({ "ad_id": world.accounts.ad.id });
    let answer = world.send((Method::POST, "/posts"), body).await;
    assert_eq!(answer.status, StatusCode::CREATED, "{}", answer.json);
    assert_eq!(answer.json["state"], "writing");
    assert_eq!(answer.json["product"]["title"], "");
    answer.json
}

async fn save_empty_read(world: &PostWorld) {
    let outcome = SearchOutcome {
        state: SearchState::Failed,
        row_count: 0,
        shop_id: None,
        next_try_at: None,
    };
    world.accounts.save_shop_read(DOMAIN, &outcome).await;
}

async fn count_posts_left(world: &PostWorld) -> Value {
    let allowance = world.send((Method::GET, "/posts/allowance"), Value::Null);
    allowance.await.json["posts_left"].clone()
}

#[tokio::test]
async fn read_products_with_site() {
    let world = build_late_world().await;
    let jobs = world.accounts.jobs.jobs.lock().unwrap().clone();
    let requests = jobs.iter().map(|job| job.request.to_string());
    let requests: Vec<String> = requests.collect();
    assert!(requests.len() >= 2, "{requests:?}");
    let is_product_read = |text: &String| text.contains("products.json");
    assert!(requests.iter().any(is_product_read), "{requests:?}");
}

async fn save_found_read(world: &PostWorld) {
    let shop = world.accounts.save_shop(DOMAIN).await;
    let own = world.send((Method::GET, "/posts/products"), Value::Null);
    assert_eq!(own.await.json["is_reading"], json!(true));
    let draft: ProductDraft = serde_json::from_value(json!({
        "source": "shopify", "source_url": "https://late.example/products/1",
        "title": "Morning Beans", "price": 1200, "currency": "USD", "sales_rank": 1,
    }))
    .unwrap();
    let shops = &world.accounts.shops;
    shops.save_shop_product(&shop, &draft).await.unwrap();
    let outcome = SearchOutcome {
        state: SearchState::Found,
        row_count: 1,
        shop_id: Some(shop.id),
        next_try_at: None,
    };
    world.accounts.save_shop_read(DOMAIN, &outcome).await;
}

#[tokio::test]
async fn write_after_late_read() {
    let world = build_late_world().await;
    let post = start_post(&world).await;
    save_found_read(&world).await;
    let post = world.wait_for_post(post["id"].as_str().unwrap()).await;
    assert_eq!(post["state"], "ready");
    assert_eq!(post["product"]["title"], "Morning Beans");
}

#[tokio::test]
async fn write_with_own_product() {
    let world = build_late_world().await;
    let post = start_post(&world).await;
    save_empty_read(&world).await;
    let post = world.wait_for_post(post["id"].as_str().unwrap()).await;
    assert_eq!(post["state"], "failed");
    assert_eq!(count_posts_left(&world).await, json!(3));
    let text = json!({ "product_text": "Our house beans" });
    let answer = world.update_post(&post, ("product", text)).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    let key = format!("images/{}", "a".repeat(64));
    let own = json!({ "product_text": "Our house beans", "image_key": key });
    let answer = world.update_post(&post, ("product", own.clone())).await;
    assert_eq!(answer.json["state"], "writing", "{}", answer.json);
    let post = world.wait_for_post(post["id"].as_str().unwrap()).await;
    assert_eq!(post["state"], "ready");
    assert_eq!(post["product"]["title"], "Our house beans");
    assert_eq!(count_posts_left(&world).await, json!(2));
    let answer = world.update_post(&post, ("product", own)).await;
    assert_eq!(answer.status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn reject_post_without_product() {
    let world = build_late_world().await;
    save_empty_read(&world).await;
    let body = json!({ "ad_id": world.accounts.ad.id });
    let answer = world.send((Method::POST, "/posts"), body).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn format_topic_after_read() {
    let world = build_late_world().await;
    let body = json!({ "angle": "reason" });
    let answer = world.send((Method::POST, "/posts"), body).await;
    assert_eq!(answer.json["theme"], "Say why people buy your product");
    save_found_read(&world).await;
    let id = answer.json["id"].as_str().unwrap();
    let post = world.wait_for_post(id).await;
    assert_eq!(post["state"], "ready");
    assert_eq!(post["theme"], "Say why people buy Morning Beans");
}
