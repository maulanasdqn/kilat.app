#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use std::sync::atomic::Ordering;

use axum::http::{Method, StatusCode};
use common::account_world::AccountWorld;
use common::post_world::PostWorld;
use serde_json::{json, Value};

fn build_ad_body(world: &PostWorld) -> Value {
    json!({ "ad_id": world.accounts.ad.id })
}

#[tokio::test]
async fn reject_post_when_closed() {
    let world = AccountWorld::build().await;
    let cookie = world.create_person_session("first@example.com").await;
    let person = world.send((Method::GET, "/account"), Some(&cookie), Value::Null);
    assert_eq!(person.await.json["can_write"], json!(false));
    for path in ["/posts", "/posts/allowance"] {
        let answer = world.send((Method::GET, path), Some(&cookie), Value::Null);
        assert_eq!(answer.await.status, StatusCode::SERVICE_UNAVAILABLE);
    }
}

#[tokio::test]
async fn write_post_from_ad() {
    let world = PostWorld::build().await;
    let post = world.create_post(build_ad_body(&world)).await;
    assert_eq!(post["state"], "ready");
    assert_eq!(post["language"], "English");
    assert_eq!(post["product"]["title"], "Coffee grinder");
    let claims = json!([{
        "sentence": "Most bags do not say it.", "true_sentence": "We write the day on each bag.",
        "is_own": false, "needs_link": false,
    }]);
    assert_eq!(post["claims"], claims);
    let request = world.writer.requests.lock().unwrap()[0].clone();
    assert_eq!(request.facts.price.as_deref(), Some("$14.00"));
    assert_eq!(request.facts.product_text, "Whole beans in a paper bag");
    assert!(request.reasons.is_some());
    let allowance = world.send((Method::GET, "/posts/allowance"), Value::Null);
    assert_eq!(allowance.await.json["posts_left"], json!(2));
}

#[tokio::test]
async fn write_again_after_copy() {
    let world = PostWorld::build().await;
    world.writer.copies.store(1, Ordering::Relaxed);
    let post = world.create_post(build_ad_body(&world)).await;
    assert_eq!(post["words"]["text"], "Most bags do not say it. Ours do.");
    assert!(world.writer.requests.lock().unwrap()[1].is_too_close);
    world.writer.copies.store(9, Ordering::Relaxed);
    let post = world.create_post(build_ad_body(&world)).await;
    assert_eq!(post["state"], "failed");
}

#[tokio::test]
async fn count_nothing_after_failure() {
    let world = PostWorld::build().await;
    world.writer.is_broken.store(true, Ordering::Relaxed);
    let post = world.create_post(build_ad_body(&world)).await;
    assert_eq!(post["state"], "failed");
    let allowance = world.send((Method::GET, "/posts/allowance"), Value::Null);
    assert_eq!(allowance.await.json["posts_left"], json!(3));
    world.writer.is_broken.store(false, Ordering::Relaxed);
    let again = json!({ "change": "again" });
    let answer = world.update_post(&post, ("changes", again)).await;
    assert_eq!(answer.json["state"], "writing");
    let post = world.wait_for_post(post["id"].as_str().unwrap()).await;
    assert_eq!(post["state"], "ready");
    assert_eq!(post["change_count"], json!(0));
}

#[tokio::test]
async fn stop_at_monthly_limit() {
    let world = PostWorld::build().await;
    let idea = json!({ "idea": "Our house blend is fresh" });
    for _ in 0..3 {
        let post = world.create_post(idea.clone()).await;
        assert_eq!(post["product"]["title"], "House Blend 250 g");
    }
    let answer = world.send((Method::POST, "/posts"), idea).await;
    assert_eq!(answer.status, StatusCode::PAYMENT_REQUIRED);
    let message = answer.json["error"].as_str().unwrap();
    assert!(message.contains("New posts start on"), "{message}");
}

#[tokio::test]
async fn hide_post_from_others() {
    let world = PostWorld::build().await;
    let post = world.create_post(build_ad_body(&world)).await;
    let cookie = world
        .accounts
        .create_person_session("other@example.com")
        .await;
    let path = format!("/posts/{}", post["id"].as_str().unwrap());
    let call = (Method::GET, path.as_str());
    let answer = world.accounts.send(call, Some(&cookie), Value::Null).await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
    let list = world
        .accounts
        .send((Method::GET, "/posts"), Some(&cookie), Value::Null);
    assert_eq!(list.await.json, json!([]));
}

#[tokio::test]
async fn show_post_on_board() {
    let world = PostWorld::build().await;
    let ad_id = json!(world.accounts.ad.id);
    let draft = json!({ "kind": "ad", "target_id": ad_id, "title": "Fresh beans" });
    let saved = world.send((Method::POST, "/bookmarks"), draft).await;
    let folder = saved.json["folder"]["id"].as_str().unwrap();
    let path = format!("/folders/{folder}");
    let board = world.send((Method::GET, &path), Value::Null).await;
    assert_eq!(board.json["posts"], json!([]));
    let first = world.create_post(build_ad_body(&world)).await;
    let last = world.create_post(build_ad_body(&world)).await;
    let board = world.send((Method::GET, &path), Value::Null).await;
    let rows = json!([
        { "id": last["id"], "ad_id": ad_id }, { "id": first["id"], "ad_id": ad_id },
    ]);
    assert_eq!(board.json["posts"], rows);
}
