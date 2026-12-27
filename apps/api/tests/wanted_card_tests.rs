#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use std::sync::atomic::Ordering;
use std::time::Duration;

use axum::http::{Method, StatusCode};
use chrono::Utc;
use common::credit_world::CreditWorld;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_batch::{BatchIdea, BatchRepository, BatchRow, PostBatch};
use kilat_core::domain::post_port::PostRepository;
use serde_json::{json, Value};

const WRITING: &str = "/plan/writing";

async fn build_world(credits: i64, is_plain: bool) -> CreditWorld {
    let world = CreditWorld::build(credits).await;
    world.accept_email().await;
    world
        .posts
        .writer
        .is_plain
        .store(is_plain, Ordering::Relaxed);
    world
}

fn build_idea(title: &str, has_cards: bool) -> Value {
    json!({ "title": title, "theme": title, "has_cards": has_cards })
}

async fn wait_for_cards(world: &CreditWorld, id: &str) -> Value {
    let path = format!("/posts/{id}");
    for _ in 0..300 {
        let post = world.load(&path).await;
        let is_writing = post["state"] == "writing" || post["carousel"]["state"] == "writing";
        if !is_writing {
            return post;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("The carousel is not ready.");
}

async fn create_carousel(world: &CreditWorld) -> Value {
    let body = json!({ "idea": "Old beans", "has_cards": true });
    let started = world.posts.send((Method::POST, "/posts"), body).await;
    assert_eq!(started.status, StatusCode::CREATED, "{}", started.json);
    assert_eq!(started.json["carousel"]["state"], "writing");
    wait_for_cards(world, started.json["id"].as_str().unwrap()).await
}

#[tokio::test]
async fn write_post_then_cards() {
    let world = build_world(500, true).await;
    let post = create_carousel(&world).await;
    assert_eq!(post["words"]["text"], "Ours do.");
    let carousel = &post["carousel"];
    let shown = (&carousel["state"], &carousel["is_wanted"]);
    assert_eq!(shown, (&json!("ready"), &json!(true)));
    assert!(carousel["cards"].as_array().unwrap().len() > 3, "{post}");
    world.wait_for_credits(500 - 2 * 74).await;
}

#[tokio::test]
async fn write_both_after_failure() {
    let world = build_world(200, true).await;
    world.posts.writer.is_broken.store(true, Ordering::Relaxed);
    let body = json!({ "idea": "Old beans", "has_cards": true });
    let failed = world.posts.create_post(body).await;
    assert_eq!(failed["state"], "failed");
    world.wait_for_credits(200).await;
    world.posts.writer.is_broken.store(false, Ordering::Relaxed);
    let again = ("changes", json!({ "change": "again" }));
    let answer = world.posts.update_post(&failed, again).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
    let post = wait_for_cards(&world, failed["id"].as_str().unwrap()).await;
    assert_eq!(post["carousel"]["state"], "ready", "{post}");
    world.wait_for_credits(200 - 2 * 74).await;
}

#[tokio::test]
async fn stop_cards_before_check() {
    let world = build_world(500, false).await;
    let post = create_carousel(&world).await;
    assert!(!post["claims"].as_array().unwrap().is_empty());
    assert_eq!(post["carousel"]["state"], "failed");
    let problem = post["carousel"]["problem"].as_str().unwrap();
    assert!(
        problem.contains("your site does not say each sentence"),
        "{problem}"
    );
    world.wait_for_credits(500 - 74).await;
}

#[tokio::test]
async fn show_whole_price() {
    let world = build_world(147, true).await;
    let body = json!({ "idea": "Old beans", "has_cards": true });
    let answer = world.posts.send((Method::POST, "/posts"), body).await;
    assert_eq!(answer.status, StatusCode::PAYMENT_REQUIRED);
    let line = "This needs 148 credits. You have 147.";
    assert_eq!(answer.json["error"], line);
    assert_eq!(world.load("/posts").await, json!([]));
    world.wait_for_credits(147).await;
}

#[tokio::test]
async fn write_week_with_carousel() {
    let world = build_world(148, true).await;
    let ideas = [build_idea("Two cups", true), build_idea("One bag", false)];
    let send = |ideas: &[Value]| {
        let body = json!({ "ideas": ideas });
        world.posts.send((Method::POST, WRITING), body)
    };
    let answer = send(&ideas).await;
    assert_eq!(answer.status, StatusCode::PAYMENT_REQUIRED);
    let answer = send(&ideas[..1]).await;
    assert_eq!(answer.status, StatusCode::ACCEPTED, "{}", answer.json);
    world.wait_for_credits(0).await;
    let row = world.load(WRITING).await["rows"][0].clone();
    let post = wait_for_cards(&world, row["post_id"].as_str().unwrap()).await;
    assert_eq!(post["carousel"]["state"], "ready", "{post}");
}

#[tokio::test]
async fn wait_for_whole_price() {
    let world = build_world(100, true).await;
    let build_row = |has_cards| BatchRow {
        idea: BatchIdea {
            title: "Two cups".to_string(),
            has_cards,
            ..BatchIdea::default()
        },
        needs_credits: true,
        ..BatchRow::default()
    };
    let batch = PostBatch {
        workspace_id: world.find_workspace(),
        person_id: None,
        rows: vec![build_row(true), build_row(false)],
        is_open: false,
        moved_at: Utc::now(),
        seen_at: None,
        weekly: None,
    };
    world.posts.posts.start_batch(&batch).await.unwrap();
    let wait = world.load(WRITING).await["wait"].clone();
    let shown = (&wait["open"], &wait["credits"], &wait["stop"]);
    assert_eq!(shown, (&json!(0), &json!(222), &json!("credits")));
    for period in world.credits.periods.lock().unwrap().values_mut() {
        period.granted = 200;
    }
    let wait = world.load(WRITING).await["wait"].clone();
    let shown = (&wait["open"], &wait["credits"], &wait["stop"]);
    assert_eq!(shown, (&json!(1), &json!(148), &Value::Null));
}

#[tokio::test]
async fn show_carousel_in_results() {
    let world = build_world(500, true).await;
    let created = create_carousel(&world).await;
    let id: uuid::Uuid = serde_json::from_value(created["id"].clone()).unwrap();
    let owner = world.find_workspace();
    let posts = &world.posts.posts;
    let post = posts.find_post(owner, id).await.unwrap().unwrap();
    let mut row = serde_json::to_value(&post).unwrap();
    row["posted"] = json!([{ "place": "instagram", "posted_at": Utc::now() }]);
    let post: Post = serde_json::from_value(row).unwrap();
    posts.save_post(&post).await.unwrap();
    let row = world.load("/results?max=20").await["rows"][0].clone();
    assert_eq!(row["is_carousel"], true, "{row}");
    assert_eq!(row["card"], created["carousel"]["cards"][0]);
}
