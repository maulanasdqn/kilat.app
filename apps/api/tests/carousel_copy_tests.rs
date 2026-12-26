#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use std::sync::atomic::Ordering;
use std::time::Duration;

use axum::http::{Method, StatusCode};
use common::account_world::Answer;
use common::credit_world::CreditWorld;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_port::PostRepository;
use serde_json::{json, Value};

struct CopyWorld {
    credits: CreditWorld,
    id: String,
}

impl CopyWorld {
    async fn build(credits: i64) -> Self {
        let credits = CreditWorld::build(credits).await;
        credits.accept_email().await;
        let idea = json!({ "idea": "Old beans" });
        let post = credits.posts.create_post(idea).await;
        let id = post["id"].as_str().unwrap().to_string();
        let mut post: Post = serde_json::from_value(post).unwrap();
        post.claims = Vec::new();
        credits.posts.posts.save_post(&post).await.unwrap();
        Self { credits, id }
    }

    async fn send(&self, (method, path): (Method, &str)) -> Answer {
        let call = (method, path);
        self.credits.posts.send(call, Value::Null).await
    }

    async fn create_copy(&self) -> Answer {
        let path = format!("/posts/{}/carousel/copy", self.id);
        self.send((Method::POST, &path)).await
    }

    async fn find_copy(&self) -> Value {
        let path = format!("/posts/{}/carousel/copy", self.id);
        self.send((Method::GET, &path)).await.json
    }

    async fn wait_for_copy(&self) -> Value {
        for _ in 0..200 {
            let copy = self.find_copy().await;
            if copy["carousel"]["state"] != "writing" {
                return copy;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("The carousel is not ready.");
    }
}

#[tokio::test]
async fn create_one_copy() {
    let world = CopyWorld::build(500).await;
    assert!(world.find_copy().await.is_null());
    let path = format!("/posts/{}", world.id);
    let source = world.send((Method::GET, &path)).await.json;
    let started = world.create_copy().await;
    assert_eq!(started.status, StatusCode::ACCEPTED, "{}", started.json);
    let copy = world.wait_for_copy().await;
    assert_ne!(copy["id"], source["id"]);
    for name in ["words", "proofs", "product", "language", "changes_left"] {
        assert_eq!(copy[name], source[name], "{name}");
    }
    assert_eq!(copy["state"], "ready");
    assert!(copy["plan"].is_null());
    assert_eq!(copy["carousel"]["cards"].as_array().unwrap().len(), 5);
    world.credits.wait_for_credits(500 - 2 * 74).await;
    let again = world.create_copy().await;
    assert_eq!(again.status, StatusCode::OK);
    assert_eq!(again.json["id"], copy["id"]);
    world.credits.wait_for_credits(500 - 2 * 74).await;
    let source = world.send((Method::GET, &path)).await.json;
    assert!(source["carousel"].is_null());
}

#[tokio::test]
async fn pay_one_copy() {
    let world = CopyWorld::build(500).await;
    let calls = tokio::join!(
        world.create_copy(),
        world.create_copy(),
        world.create_copy()
    );
    let copy = world.wait_for_copy().await;
    for answer in [calls.0, calls.1, calls.2] {
        assert_eq!(answer.json["id"], copy["id"], "{}", answer.json);
    }
    world.credits.wait_for_credits(500 - 2 * 74).await;
}

#[tokio::test]
async fn restore_failed_copy_credits() {
    let world = CopyWorld::build(500).await;
    let writer = &world.credits.posts.writer;
    writer.is_broken.store(true, Ordering::Relaxed);
    world.create_copy().await;
    let copy = world.wait_for_copy().await;
    assert_eq!(copy["carousel"]["state"], "failed");
    assert_eq!(copy["state"], "ready");
    world.credits.wait_for_credits(500 - 74).await;
}

#[tokio::test]
async fn stop_copy_without_credits() {
    let world = CopyWorld::build(80).await;
    let answer = world.create_copy().await;
    assert_eq!(answer.status, StatusCode::PAYMENT_REQUIRED);
    assert!(world.find_copy().await.is_null());
}

#[tokio::test]
async fn hide_copy_from_strangers() {
    let world = CopyWorld::build(500).await;
    world.create_copy().await;
    let accounts = &world.credits.posts.accounts;
    let cookie = accounts.create_person_session("other@example.com").await;
    let path = format!("/posts/{}/carousel/copy", world.id);
    let call = (Method::POST, path.as_str());
    let answer = accounts.send(call, Some(&cookie), Value::Null).await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND, "{}", answer.json);
    let call = (Method::GET, path.as_str());
    let answer = accounts.send(call, Some(&cookie), Value::Null).await;
    assert!(answer.json.is_null(), "{}", answer.json);
}
