#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::account_world::Answer;
use common::build_marketing_state;
use common::post_world::PostWorld;
use kilat_core::domain::marketing::ProductDraft;
use serde_json::{json, Value};

const LINK: &str = "/posts/products/link";

async fn build_big_shop() -> PostWorld {
    let marketing = build_marketing_state();
    let shops = marketing.shops.clone();
    let world = PostWorld::build_from(marketing).await;
    for rank in 3..=250 {
        let title = match rank {
            180 => "Walnut scoop".to_string(),
            _ => format!("Mug no. {rank}"),
        };
        let draft: ProductDraft = serde_json::from_value(json!({
            "source": "shopify", "source_url": format!("https://glow.com/products/{rank}"),
            "title": title, "price": 1400, "currency": "USD", "sales_rank": rank,
        }))
        .unwrap();
        let shop = &world.accounts.shop;
        shops.save_shop_product(shop, &draft).await.unwrap();
    }
    world
}

async fn load_products(world: &PostWorld, path: &str) -> Value {
    let answer = world.send((Method::GET, path), Value::Null).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
    answer.json
}

async fn send_link(world: &PostWorld, link: &str) -> Answer {
    world
        .send((Method::POST, LINK), json!({ "link": link }))
        .await
}

fn list_titles(answer: &Value) -> Vec<&str> {
    let rows = answer["products"].as_array().unwrap().iter();
    rows.map(|row| row["title"].as_str().unwrap()).collect()
}

#[tokio::test]
async fn compare_all_products() {
    let world = build_big_shop().await;
    let own = load_products(&world, "/posts/products?text=Our%20new%20walnut%20scoop").await;
    assert_eq!(list_titles(&own)[0], "Walnut scoop");
    assert_eq!((&own["count"], list_titles(&own).len()), (&json!(250), 20));
    let post = world
        .create_post(json!({ "idea": "Our new walnut scoop" }))
        .await;
    assert_eq!(post["product"]["title"], "Walnut scoop");
    let scoop = own["products"][0]["id"].as_str().unwrap();
    let path = format!("/posts/products?text=Coffee%20grinder&product_id={scoop}");
    let chosen = load_products(&world, &path).await;
    assert_eq!(
        list_titles(&chosen)[..2],
        ["Walnut scoop", "Coffee grinder"]
    );
}

#[tokio::test]
async fn find_product_by_part() {
    let world = build_big_shop().await;
    let first = load_products(&world, "/posts/products/list").await;
    assert_eq!(first["website"], "glow.com");
    assert_eq!(
        (&first["total"], &first["count"]),
        (&json!(250), &json!(250))
    );
    let titles = list_titles(&first);
    assert_eq!((titles[0], titles.len()), ("Coffee grinder", 30));
    let last = load_products(&world, "/posts/products/list?page=9").await;
    assert_eq!(list_titles(&last).len(), 10);
    let found = load_products(&world, "/posts/products/list?q=scoop%20WAL").await;
    assert_eq!(list_titles(&found), ["Walnut scoop"]);
    assert_eq!((&found["total"], &found["count"]), (&json!(1), &json!(250)));
}

#[tokio::test]
async fn read_product_from_link() {
    let world = PostWorld::build().await;
    let known = send_link(&world, "www.glow.com/products/2?variant=4").await;
    assert_eq!(known.json["title"], "House Blend 250 g");
    let page = json!({
        "title": "Travel kettle", "url": "https://glow.com/products/travel-kettle",
        "image": "https://cdn.glow.com/kettle.jpg", "price": "39.00", "choices": "",
    });
    *world.accounts.jobs.extracted.lock().unwrap() = Some(json!({ "script": page }));
    let new = send_link(&world, "https://glow.com/products/travel-kettle").await;
    assert_eq!(new.status, StatusCode::OK, "{}", new.json);
    assert_eq!(new.json["price"], 3_900);
    let own = load_products(&world, "/posts/products/list?q=kettle").await;
    assert_eq!(own["products"][0]["id"], new.json["id"]);
}

#[tokio::test]
async fn reject_wrong_link() {
    let world = PostWorld::build().await;
    for (link, text) in [
        ("https://other.com/products/mug", "is not from glow.com"),
        ("a new mug", "is not from glow.com"),
        ("glow.com/pages/about", "shows no product"),
        ("glow.com/products/mug", "could not read"),
    ] {
        let answer = send_link(&world, link).await;
        assert_eq!(answer.status, StatusCode::BAD_REQUEST, "{link}");
        let error = answer.json["error"].as_str().unwrap();
        assert!(error.contains(text), "{error}");
    }
    let gone = json!({ "script": { "is_gone": true } });
    *world.accounts.jobs.extracted.lock().unwrap() = Some(gone);
    let answer = send_link(&world, "glow.com/products/mug").await;
    let error = answer.json["error"].as_str().unwrap();
    assert!(error.contains("does not show"), "{error}");
}
