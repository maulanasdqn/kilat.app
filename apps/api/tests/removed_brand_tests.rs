#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::account_world::{AccountWorld, Answer};
use common::credit_world::{CreditWorld, PLAN};
use serde_json::{json, Value};

const BRANDS: &str = "/account/brands";

async fn send(world: &CreditWorld, path: &str) -> Answer {
    world.posts.send((Method::POST, path), Value::Null).await
}

async fn save_name(world: &CreditWorld, name: &str) {
    let body = json!({
        "step": "done", "name": name, "offer": "Coffee", "product_types": ["Coffee beans"],
    });
    let answer = world.posts.send((Method::PUT, "/brand"), body).await;
    assert!(answer.status.is_success(), "{}", answer.json);
}

async fn build_brands(count: usize) -> CreditWorld {
    let world = CreditWorld::build(500).await;
    save_name(&world, "Brand 1").await;
    let call = (Method::POST, "/credits/checkout");
    let paid = world.posts.send(call, json!({ "plan": "pro" })).await;
    assert_eq!(paid.status, StatusCode::OK, "{}", paid.json);
    let first = world.load(BRANDS).await["brands"][0].clone();
    for index in 2..=count {
        assert_eq!(send(&world, BRANDS).await.status, StatusCode::CREATED);
        save_name(&world, &format!("Brand {index}")).await;
        send(&world, &get_path(&first, "open")).await;
    }
    world
}

fn get_path(brand: &Value, action: &str) -> String {
    format!("{BRANDS}/{}/{action}", brand["id"].as_str().unwrap())
}

#[tokio::test]
async fn remove_and_restore() {
    let world = build_brands(3).await;
    let page = world.load(BRANDS).await;
    assert_eq!(
        (&page["can_remove"], &page["can_add"], &page["removed"]),
        (&json!(true), &json!(false), &json!([]))
    );
    assert_eq!(page["brands"][2]["planned"], 0);
    let credits = world.load(PLAN).await;
    let third = page["brands"][2].clone();
    let removed = send(&world, &get_path(&third, "remove")).await;
    assert_eq!(removed.status, StatusCode::OK, "{}", removed.json);
    assert_eq!(removed.json["brand_name"], "Brand 1");
    assert_eq!(removed.json["brand_count"], 2);
    let page = world.load(BRANDS).await;
    assert_eq!(page["can_add"], true);
    assert_eq!(page["removed"][0]["name"], "Brand 3");
    assert_eq!(page["removed"][0]["last_day"], page["last_day"]);
    assert_eq!(world.load(PLAN).await, credits);
    let missing = send(&world, &get_path(&third, "open")).await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    let back = send(&world, &get_path(&third, "restore")).await;
    assert_eq!(back.status, StatusCode::OK, "{}", back.json);
    assert_eq!(back.json["brand_count"], 3);
    let page = world.load(BRANDS).await;
    assert_eq!(
        page["brands"][2],
        json!({ "id": third["id"], "name": "Brand 3",
        "color": third["color"], "is_open": false, "is_in_setup": false, "wait": null, "waiting": 0, "planned": 0,
        "next_time": null })
    );
    assert_eq!(page["removed"], json!([]));
}

#[tokio::test]
async fn wait_for_free_place() {
    let world = build_brands(3).await;
    let page = world.load(BRANDS).await;
    let third = page["brands"][2].clone();
    let removed = send(&world, &get_path(&third, "remove")).await;
    assert_eq!(removed.status, StatusCode::OK, "{}", removed.json);
    assert_eq!(send(&world, BRANDS).await.status, StatusCode::CREATED);
    let refused = send(&world, &get_path(&third, "restore")).await;
    assert_eq!(refused.status, StatusCode::PAYMENT_REQUIRED);
    let page = world.load(BRANDS).await;
    assert_eq!(page["removed"][0]["id"], third["id"]);
}

#[tokio::test]
async fn reject_last_brand() {
    let world = build_brands(1).await;
    let page = world.load(BRANDS).await;
    assert_eq!(page["can_remove"], false);
    let refused = send(&world, &get_path(&page["brands"][0], "remove")).await;
    assert_eq!(refused.status, StatusCode::BAD_REQUEST);
    let missing = send(&world, &get_path(&page["brands"][0], "restore")).await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    let others = AccountWorld::build().await;
    let cookie = others.create_person_session("ana@example.com").await;
    let path = get_path(&page["brands"][0], "remove");
    let call = (Method::POST, path.as_str());
    let refused = others.send(call.clone(), Some(&cookie), Value::Null).await;
    assert_eq!(refused.status, StatusCode::NOT_FOUND);
    let visitor = others.send(call, None, Value::Null).await;
    assert_eq!(visitor.status, StatusCode::UNAUTHORIZED);
}
