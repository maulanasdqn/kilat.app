#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::post_world::PostWorld;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_port::PostRepository;
use serde_json::{json, Value};

const OLD: &str = "Take one bag for $14.";

fn set_shop_page(world: &PostWorld, page: &Value) {
    *world.accounts.jobs.extracted.lock().unwrap() = Some(json!({ "script": page }));
}

async fn build_priced_post(world: &PostWorld) -> Value {
    let post = world.create_post(json!({ "idea": "Fresh beans" })).await;
    let words = json!({ "first_line": "Fresh beans.", "text": "Ours do.", "last_line": OLD });
    let path = format!("/posts/{}/words", post["id"].as_str().unwrap());
    world.send((Method::PUT, path.as_str()), words).await.json
}

async fn set_old_price(world: &PostWorld, post: &Value) {
    let mut saved: Post = serde_json::from_value(post.clone()).unwrap();
    saved.product.price_read_at = None;
    world.posts.save_post(&saved).await.unwrap();
}

#[tokio::test]
async fn read_shop_before_writing() {
    let world = PostWorld::build().await;
    set_shop_page(
        &world,
        &json!({ "price": "17.00", "choices": "Size: 250 g", "details": "Made of paper" }),
    );
    let post = world.create_post(json!({ "idea": "Fresh beans" })).await;
    assert_eq!(post["product"]["price"], json!(1700));
    let request = world.writer.requests.lock().unwrap()[0].clone();
    assert_eq!(request.facts.price.as_deref(), Some("$17.00"));
    assert_eq!(request.facts.product_text, "Made of paper\nSize: 250 g");
    let job = world.accounts.jobs.jobs.lock().unwrap()[0].clone();
    let url = job.request["url"].as_str().unwrap();
    assert!(url.starts_with("https://glow.com/products/"), "{url}");
}

#[tokio::test]
async fn stop_wrong_price() {
    let world = PostWorld::build().await;
    let post = build_priced_post(&world).await;
    assert_eq!(post["is_price_old"], json!(false));
    set_old_price(&world, &post).await;
    let early = world.update_post(&post, ("used", Value::Null)).await;
    assert_eq!(early.status, StatusCode::BAD_REQUEST);
    set_shop_page(&world, &json!({ "price": "17.00", "choices": "" }));
    let read = world.update_post(&post, ("price", Value::Null)).await.json;
    let claim = &read["claims"][0];
    assert_eq!(claim["true_sentence"], "Take one bag for $17.");
    assert_eq!(claim["price"]["doubt"], "changed");
    let link = "https://glow.com";
    for choice in ["yes", "proof"] {
        let body = json!({ "sentence": OLD, "choice": choice, "link": link });
        let bad = world.update_post(&post, ("claims", body)).await;
        assert_eq!(bad.status, StatusCode::BAD_REQUEST);
    }
    let body = json!({ "sentence": OLD, "choice": "true" });
    let fixed = world.update_post(&post, ("claims", body)).await.json;
    assert_eq!(fixed["words"]["last_line"], "Take one bag for $17.");
    assert_eq!(fixed["claims"], json!([]));
    let used = world.update_post(&post, ("used", Value::Null)).await;
    assert!(used.json["used_at"].is_string());
}

#[tokio::test]
async fn accept_price_after_failure() {
    let world = PostWorld::build().await;
    let post = build_priced_post(&world).await;
    set_old_price(&world, &post).await;
    let read = world.update_post(&post, ("price", Value::Null)).await.json;
    assert_eq!(read["claims"][0]["price"]["doubt"], "unread");
    let yes = json!({ "sentence": OLD, "choice": "yes" });
    let known = world.update_post(&post, ("claims", yes)).await.json;
    assert_eq!(
        (&known["claims"], &known["is_price_old"]),
        (&json!([]), &json!(false))
    );
    let used = world.update_post(&post, ("used", Value::Null)).await;
    assert_eq!(used.status, StatusCode::OK);
}
