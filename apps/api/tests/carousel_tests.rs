#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use std::sync::atomic::Ordering;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use common::account_world::Answer;
use common::credit_world::CreditWorld;
use common::post_world::PostWorld;
use http_body_util::BodyExt;
use kilat_api::http::build_router;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_port::PostRepository;
use serde_json::{json, Value};
use tower::ServiceExt;

struct CardWorld {
    credits: CreditWorld,
    id: String,
}

impl CardWorld {
    async fn build(credits: i64) -> Self {
        let credits = CreditWorld::build(credits).await;
        credits.accept_email().await;
        let post = credits
            .posts
            .create_post(json!({ "idea": "Old beans" }))
            .await;
        let id = post["id"].as_str().unwrap().to_string();
        let mut post: Post = serde_json::from_value(post).unwrap();
        post.claims = Vec::new();
        credits.posts.posts.save_post(&post).await.unwrap();
        Self { credits, id }
    }

    fn get_posts(&self) -> &PostWorld {
        &self.credits.posts
    }

    async fn send(&self, (method, action): (Method, &str), body: Value) -> Answer {
        let path = format!("/posts/{}{action}", self.id);
        self.get_posts().send((method, path.as_str()), body).await
    }

    async fn wait_for_cards(&self) -> Value {
        for _ in 0..200 {
            let post = self.send((Method::GET, ""), Value::Null).await.json;
            if post["carousel"]["state"] != "writing" {
                return post["carousel"].clone();
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("The carousel is not ready.");
    }

    async fn create_cards(&self) -> Value {
        let started = self.send((Method::POST, "/carousel"), Value::Null).await;
        assert_eq!(started.status, StatusCode::ACCEPTED, "{}", started.json);
        assert_eq!(started.json["carousel"]["state"], "writing");
        self.wait_for_cards().await
    }

    async fn save_cards(&self, cards: &Value) -> Answer {
        let body = json!({ "cards": cards });
        self.send((Method::PUT, "/carousel"), body).await
    }

    async fn read_file(&self, action: &str) -> (StatusCode, Vec<u8>) {
        let request = Request::builder()
            .uri(format!("/api/v1/posts/{}/carousel/{action}", self.id))
            .header("cookie", &self.get_posts().cookie)
            .body(Body::empty())
            .unwrap();
        let state = self.get_posts().accounts.state.clone();
        let answer = build_router(state).oneshot(request).await.unwrap();
        let status = answer.status();
        let bytes = answer.into_body().collect().await.unwrap().to_bytes();
        (status, bytes.to_vec())
    }
}

#[tokio::test]
async fn create_true_cards() {
    let world = CardWorld::build(500).await;
    let carousel = world.create_cards().await;
    assert_eq!(carousel["state"], "ready", "{carousel}");
    let cards = carousel["cards"].as_array().unwrap();
    assert_eq!(cards.len(), 5);
    assert_eq!(cards[1]["small"], "We write the day on each bag.");
    assert_eq!(cards[4]["large"], "Try one bag");
    let texts = carousel["cards"].to_string();
    assert!(!texts.contains("$3"), "{texts}");
    let plan = world.credits.wait_for_credits(500 - 2 * 74).await;
    let work = plan["work"].as_array().unwrap();
    assert!(work
        .iter()
        .any(|row| row["work"] == "carousel" && row["count"] == 1));
    let (status, bytes) = world.read_file("0").await;
    assert_eq!(status, StatusCode::OK);
    assert!(bytes.starts_with(&[0xff, 0xd8, 0xff]));
    assert_eq!(world.read_file("5").await.0, StatusCode::NOT_FOUND);
    let words = "preview?place=1&large=Fresh%20%26%20new&color=%23141414";
    assert_eq!(world.read_file(words).await.0, StatusCode::OK);
}

#[tokio::test]
async fn add_credits_after_failure() {
    let world = CardWorld::build(500).await;
    let writer = &world.get_posts().writer;
    writer.is_broken.store(true, Ordering::Relaxed);
    let carousel = world.create_cards().await;
    assert_eq!(carousel["state"], "failed");
    assert!(carousel["problem"].is_string());
    world.credits.wait_for_credits(500 - 74).await;
    writer.is_broken.store(false, Ordering::Relaxed);
    assert_eq!(world.create_cards().await["state"], "ready");
}

#[tokio::test]
async fn stop_without_credits() {
    let world = CardWorld::build(80).await;
    let answer = world.send((Method::POST, "/carousel"), Value::Null).await;
    assert_eq!(answer.status, StatusCode::PAYMENT_REQUIRED);
    let post = world.send((Method::GET, ""), Value::Null).await.json;
    assert!(post["carousel"].is_null());
}

#[tokio::test]
async fn update_cards_for_free() {
    let world = CardWorld::build(500).await;
    let carousel = world.create_cards().await;
    let mut cards = carousel["cards"].clone();
    cards[1]["large"] = json!("Ours do it better today");
    cards.as_array_mut().unwrap().remove(2);
    let saved = world.save_cards(&cards).await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.json);
    assert!(saved.json["claim"].is_null(), "{}", saved.json["claim"]);
    assert_eq!(saved.json["post"]["carousel"]["cards"], cards);
    let look = world
        .send((Method::POST, "/carousel/look"), Value::Null)
        .await;
    let new = &look.json["carousel"]["cards"];
    assert_eq!(new[1]["large"], cards[1]["large"]);
    assert_ne!(new[0]["color"], cards[0]["color"]);
    let body = json!({ "is_used": false });
    let one = world.send((Method::PUT, "/carousel/use"), body).await;
    assert_eq!(one.json["carousel"]["is_used"], false);
    assert_eq!(one.json["carousel"]["cards"], *new);
    world.credits.wait_for_credits(500 - 2 * 74).await;
}

#[tokio::test]
async fn validate_new_cards() {
    let world = CardWorld::build(500).await;
    let carousel = world.create_cards().await;
    for text in [
        "a".repeat(61),
        "Party \u{1F389}".into(),
        "Now $14.00".into(),
        String::new(),
    ] {
        let mut cards = carousel["cards"].clone();
        cards[1]["large"] = json!(text);
        let saved = world.save_cards(&cards).await;
        assert_eq!(
            saved.status,
            StatusCode::BAD_REQUEST,
            "{text}: {}",
            saved.json
        );
    }
    let mut cards = carousel["cards"].clone();
    cards[1]["image_key"] = json!(format!("images/{}", "a".repeat(64)));
    let saved = world.save_cards(&cards).await;
    assert_eq!(saved.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn validate_new_facts() {
    let world = CardWorld::build(500).await;
    let carousel = world.create_cards().await;
    let mut cards = carousel["cards"].clone();
    cards[1]["large"] = json!("Ready in 4 days");
    let asked = world.save_cards(&cards).await;
    assert_eq!(asked.json["claim"]["sentence"], "Ready in 4 days");
    let kept = world.wait_for_cards().await;
    assert_eq!(kept["cards"], carousel["cards"]);
    let proof = json!({ "sentence": "Ready in 4 days", "choice": "yes", "link": null });
    let body = json!({ "cards": cards, "proof": proof });
    let saved = world.send((Method::PUT, "/carousel"), body).await;
    assert!(saved.json["claim"].is_null(), "{}", saved.json);
    assert_eq!(saved.json["post"]["carousel"]["cards"], cards);
}

#[tokio::test]
async fn close_cards_after_post() {
    let world = CardWorld::build(500).await;
    let carousel = world.create_cards().await;
    let mut post = world.send((Method::GET, ""), Value::Null).await.json;
    post["used_at"] = json!(chrono::Utc::now());
    let post: Post = serde_json::from_value(post).unwrap();
    world.get_posts().posts.save_post(&post).await.unwrap();
    let saved = world.save_cards(&carousel["cards"]).await;
    assert_eq!(saved.status, StatusCode::CONFLICT);
    let look = world
        .send((Method::POST, "/carousel/look"), Value::Null)
        .await;
    assert_eq!(look.status, StatusCode::CONFLICT);
    assert_eq!(world.read_file("0").await.0, StatusCode::OK);
}
