#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use std::sync::atomic::Ordering;

use axum::http::{Method, StatusCode};
use common::account_world::Answer;
use common::credit_world::CreditWorld;
use kilat_core::domain::post::{Post, PostProof};
use kilat_core::domain::post_port::PostRepository;
use serde_json::{json, Value};

const OPEN_LINE: &str = "Most bags do not say it.";
const PROVEN: &str = "Each bag has 3 dates.";
const ALL: i64 = 500;
const ARTICLE: i64 = 148;
const POST: i64 = 74;

struct ArticleWorld {
    credits: CreditWorld,
    id: String,
}

impl ArticleWorld {
    async fn build(credits: i64) -> Self {
        let credits = CreditWorld::build(credits).await;
        credits.accept_email().await;
        let idea = json!({ "idea": "Old beans" });
        let post = credits.posts.create_post(idea).await;
        let id = post["id"].as_str().unwrap().to_string();
        let mut post: Post = serde_json::from_value(post).unwrap();
        post.claims = Vec::new();
        post.proofs = vec![PostProof {
            sentence: PROVEN.to_string(),
            link: Some("https://glow.com/day".to_string()),
        }];
        credits.posts.posts.save_post(&post).await.unwrap();
        Self { credits, id }
    }

    async fn send(&self, (method, path): (Method, &str), body: Value) -> Answer {
        self.credits.posts.send((method, path), body).await
    }

    async fn create_copy(&self) -> Answer {
        let path = format!("/posts/{}/article/copy", self.id);
        self.send((Method::POST, &path), Value::Null).await
    }

    async fn create_article(&self) -> Value {
        let started = self.create_copy().await;
        assert_eq!(started.status, StatusCode::ACCEPTED, "{}", started.json);
        let id = started.json["id"].as_str().unwrap();
        self.credits.posts.wait_for_post(id).await
    }

    async fn update(&self, article: &Value, (action, body): (&str, Value)) -> Answer {
        self.credits
            .posts
            .update_post(article, (action, body))
            .await
    }
}

#[tokio::test]
async fn create_one_article() {
    let world = ArticleWorld::build(ALL).await;
    let article = world.create_article().await;
    assert_ne!(article["id"], world.id.as_str());
    assert_eq!(article["state"], "ready");
    assert_eq!(article["words"]["first_line"], "How to read a bag");
    let parts = article["article_view"]["parts"].as_array().unwrap();
    assert_eq!(parts.len(), 3);
    assert_eq!(parts[1]["heading"], "What the day says");
    assert_eq!(article["proofs"][0]["sentence"], PROVEN);
    assert_eq!(article["claims"][0]["sentence"], OPEN_LINE);
    world.credits.wait_for_credits(ALL - POST - ARTICLE).await;
    let again = world.create_copy().await;
    assert_eq!(
        (again.status, &again.json["id"]),
        (StatusCode::OK, &article["id"])
    );
    world.credits.wait_for_credits(ALL - POST - ARTICLE).await;
    let requests = world.credits.posts.writer.requests.lock().unwrap();
    let facts = &requests.last().unwrap().facts;
    let known = facts.words_of_the_owner.as_deref().unwrap();
    assert!(
        known.contains(PROVEN) && known.contains("Old beans"),
        "{known}"
    );
}

#[tokio::test]
async fn pay_one_article() {
    let world = ArticleWorld::build(ALL).await;
    let calls = tokio::join!(world.create_copy(), world.create_copy());
    assert_eq!(calls.0.json["id"], calls.1.json["id"]);
    world.credits.wait_for_credits(ALL - POST - ARTICLE).await;
    let path = format!("/posts/{}/carousel/copy", world.id);
    let cards = world.send((Method::GET, &path), Value::Null).await;
    assert!(cards.json.is_null(), "{}", cards.json);
}

#[tokio::test]
async fn restore_failed_article() {
    let world = ArticleWorld::build(ALL).await;
    let is_broken = &world.credits.posts.writer.is_broken;
    is_broken.store(true, Ordering::Relaxed);
    let failed = world.create_article().await;
    assert_eq!(failed["state"], "failed");
    world.credits.wait_for_credits(ALL - POST).await;
    is_broken.store(false, Ordering::Relaxed);
    let again = ("changes", json!({ "change": "again" }));
    let started = world.update(&failed, again.clone()).await;
    assert_eq!(started.status, StatusCode::OK, "{}", started.json);
    let id = failed["id"].as_str().unwrap();
    let article = world.credits.posts.wait_for_post(id).await;
    assert_eq!(
        article["article_view"]["parts"].as_array().unwrap().len(),
        3
    );
    world.credits.wait_for_credits(ALL - POST - ARTICLE).await;
    let refused = world.update(&article, again).await;
    assert_eq!(refused.status, StatusCode::CONFLICT, "{}", refused.json);
}

#[tokio::test]
async fn validate_article_places() {
    let world = ArticleWorld::build(ALL).await;
    let article = world.create_article().await;
    let build = |place: &str| json!({ "places": [place], "time_zone": "UTC" });
    let open = world.update(&article, ("plan", build("wordpress"))).await;
    assert_eq!(open.status, StatusCode::BAD_REQUEST, "{}", open.json);
    let body = json!({ "sentence": OPEN_LINE, "choice": "remove" });
    let checked = world.update(&article, ("claims", body)).await;
    assert_eq!(checked.status, StatusCode::OK, "{}", checked.json);
    assert!(checked.json["claims"].as_array().unwrap().is_empty());
    let text = &checked.json["article_view"]["parts"][1]["text"];
    assert!(text.as_str().unwrap().starts_with("Ours do."), "{text}");
    let wrong = world.update(&article, ("plan", build("facebook"))).await;
    assert_eq!(wrong.status, StatusCode::BAD_REQUEST, "{}", wrong.json);
    let cards = world.update(&article, ("carousel", Value::Null)).await;
    assert_eq!(cards.status, StatusCode::BAD_REQUEST, "{}", cards.json);
}

#[tokio::test]
async fn save_one_part() {
    let world = ArticleWorld::build(ALL).await;
    let article = world.create_article().await;
    let mut parts = article["article_view"]["parts"].clone();
    parts[1] = json!({ "heading": "The day", "text": "We have 9 awards.\n\nIt is there." });
    let path = format!("/posts/{}/article", article["id"].as_str().unwrap());
    let body = json!({ "title": "A new title", "parts": parts });
    let saved = world.send((Method::PUT, &path), body.clone()).await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.json);
    assert_eq!(saved.json["article_view"]["parts"], parts);
    assert_eq!(saved.json["words"]["first_line"], "A new title");
    assert_eq!(saved.json["claims"][0]["sentence"], "We have 9 awards.");
    let empty = json!({ "title": "", "parts": parts });
    let empty = world.send((Method::PUT, &path), empty).await;
    assert_eq!(empty.status, StatusCode::BAD_REQUEST, "{}", empty.json);
    let path = format!("/posts/{}/article", world.id);
    let wrong = world.send((Method::PUT, &path), body).await;
    assert_eq!(wrong.status, StatusCode::NOT_FOUND, "{}", wrong.json);
}
