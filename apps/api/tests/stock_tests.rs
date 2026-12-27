#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::Method;
use common::marketing_world::build_marketing_state;
use common::post_world::{build_product, PostWorld};
use kilat_core::domain::marketing::ProductDraft;
use kilat_core::domain::product_stock::ProductStock;
use serde_json::{json, Value};

const IDEAS: &str = "/plan/ideas";

async fn save_product(world: &PostWorld, (title, rank): (&str, i32), stock: ProductStock) {
    let draft = ProductDraft {
        stock,
        ..build_product(title, rank)
    };
    let shops = &world.accounts.state.marketing.shops;
    let saved = shops.save_shop_product(&world.accounts.shop, &draft).await;
    saved.unwrap();
}

fn build_sold_out() -> ProductStock {
    ProductStock {
        is_sold_out: true,
        ..ProductStock::default()
    }
}

fn list_titles(rows: &Value) -> Vec<&str> {
    let rows = rows.as_array().unwrap().iter();
    rows.filter_map(|row| row["title"].as_str()).collect()
}

async fn load(world: &PostWorld, path: &str) -> Value {
    world.send((Method::GET, path), Value::Null).await.json
}

#[tokio::test]
async fn hide_sold_out_ideas() {
    let world = PostWorld::build_from(build_marketing_state()).await;
    save_product(&world, ("Coffee grinder", 1), build_sold_out()).await;
    let page = load(&world, IDEAS).await;
    let ideas = page["ideas"].as_array().unwrap();
    let mut titles = ideas.iter().map(|idea| &idea["product"]["title"]);
    assert!(!ideas.is_empty() && titles.all(|title| title != "Coffee grinder"));
    save_product(&world, ("House Blend 250 g", 2), build_sold_out()).await;
    let page = load(&world, IDEAS).await;
    assert_eq!(page["has_products"], json!(false), "{page}");
    assert_eq!(page["is_reading"], json!(false));
}

#[tokio::test]
async fn move_sold_out_last() {
    let world = PostWorld::build_from(build_marketing_state()).await;
    save_product(&world, ("Coffee grinder", 1), build_sold_out()).await;
    for path in ["/posts/products", "/posts/products/list"] {
        let own = load(&world, path).await;
        let titles = list_titles(&own["products"]);
        assert_eq!(titles, ["House Blend 250 g", "Coffee grinder"], "{path}");
        assert_eq!(own["products"][1]["is_sold_out"], json!(true));
    }
    let post = world.create_post(json!({ "idea": "Coffee grinder" })).await;
    assert_eq!(post["product"]["title"], "House Blend 250 g");
    let own = load(&world, "/posts/products").await;
    let id = &own["products"][1]["id"];
    let post = world.create_post(json!({ "idea": "A new batch", "product_id": id }));
    assert_eq!(post.await["product"]["title"], "Coffee grinder");
}

#[tokio::test]
async fn send_first_price() {
    let world = PostWorld::build_from(build_marketing_state()).await;
    let stock = ProductStock {
        has_more_prices: true,
        ..ProductStock::default()
    };
    save_product(&world, ("Coffee grinder", 1), stock).await;
    let post = world.create_post(json!({ "idea": "Coffee grinder" })).await;
    assert_eq!(post["product"]["has_more_prices"], json!(true));
    let requests = world.writer.requests.lock().unwrap();
    assert_eq!(requests[0].facts.price.as_deref(), Some("From $14.00"));
}

#[tokio::test]
async fn use_brand_without_stock() {
    let world = PostWorld::build_from(build_marketing_state()).await;
    save_product(&world, ("Coffee grinder", 1), build_sold_out()).await;
    save_product(&world, ("House Blend 250 g", 2), build_sold_out()).await;
    let own = load(&world, "/posts/products").await;
    assert_eq!((&own["products"], &own["count"]), (&json!([]), &json!(2)));
    let list = load(&world, "/posts/products/list").await;
    let id = &list["products"][0]["id"];
    let path = format!("/posts/products?product_id={}", id.as_str().unwrap());
    let own = load(&world, &path).await;
    assert_eq!(list_titles(&own["products"]), ["Coffee grinder"]);
}
