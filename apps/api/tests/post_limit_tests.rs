#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use std::sync::atomic::Ordering;

use axum::http::{Method, StatusCode};
use common::account_world::TEAM_EMAIL;
use common::post_world::PostWorld;
use serde_json::{json, Value};

async fn load_allowance(world: &PostWorld) -> Value {
    let call = (Method::GET, "/posts/allowance");
    world.send(call, Value::Null).await.json
}

#[tokio::test]
async fn stop_at_total_limit() {
    let world = PostWorld::build().await;
    world.writer.is_broken.store(true, Ordering::Relaxed);
    let idea = json!({ "idea": "Our house blend is fresh" });
    for _ in 0..4 {
        world.create_post(idea.clone()).await;
    }
    let allowance = load_allowance(&world).await;
    assert_eq!(allowance["is_closed"], true);
    assert_eq!(allowance["posts_left"], 3);
    let answer = world.send((Method::POST, "/posts"), idea).await;
    assert_eq!(answer.status, StatusCode::PAYMENT_REQUIRED);
    let line = "kilat cannot write new posts now. Your 3 posts stay yours.";
    assert_eq!(answer.json["error"], line);
    let mails = world.accounts.mailer.list_mails();
    let notes = mails.iter().filter(|mail| mail.to == TEAM_EMAIL);
    let notes: Vec<_> = notes.collect();
    assert_eq!(notes.len(), 1);
    assert!(notes[0].text.contains("4 of 4"), "{}", notes[0].text);
}

#[tokio::test]
async fn count_deleted_post() {
    let world = PostWorld::build().await;
    let post = world.create_post(json!({ "idea": "Fresh beans" })).await;
    let path = format!("/posts/{}", post["id"].as_str().unwrap());
    let call = || (Method::DELETE, path.as_str());
    let other = world.accounts.create_person_session("other@example.com");
    let other = other.await;
    let hidden = world.accounts.send(call(), Some(&other), Value::Null);
    assert_eq!(hidden.await.status, StatusCode::NOT_FOUND);
    let gone = world.send(call(), Value::Null).await;
    assert_eq!(gone.status, StatusCode::NO_CONTENT);
    let list = world.send((Method::GET, "/posts"), Value::Null).await;
    assert_eq!(list.json, json!([]));
    assert_eq!(load_allowance(&world).await["posts_left"], 2);
}

#[tokio::test]
async fn sort_products_by_words() {
    let world = PostWorld::build().await;
    let find = |text: &'static str| {
        let path = format!("/posts/products?text={text}");
        let world = &world;
        async move {
            let answer = world.send((Method::GET, path.as_str()), Value::Null).await;
            answer.json["products"][0]["title"].clone()
        }
    };
    assert_eq!(find("The%20house%20is%20open").await, "House Blend 250 g");
    assert_eq!(find("whole%20beans").await, "Coffee grinder");
    assert_eq!(find("Hello").await, "Coffee grinder");
    assert_eq!(find("Our%20blends").await, "House Blend 250 g");
}
