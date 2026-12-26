#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use std::sync::atomic::Ordering;
use std::sync::Arc;

use axum::http::{Method, StatusCode};
use common::build_marketing_state;
use common::credit_world::CreditWorld;
use common::question_world::{build_setup, build_world, load_questions, save_brand, FakeSource};
use serde_json::{json, Value};

const LOOKS: &str = "/questions/looks";

async fn build_paid_world(credits: i64, daily: i64) -> (CreditWorld, Arc<FakeSource>) {
    let (setup, source) = build_setup(daily);
    let mut marketing = build_marketing_state();
    marketing.questions = setup;
    let world = CreditWorld::build_from(marketing, (credits, true)).await;
    save_brand(&world.posts).await;
    world.accept_email().await;
    load_questions(&world.posts, "").await;
    (world, source)
}

async fn send_look(world: &CreditWorld, text: &str) -> StatusCode {
    let body = json!({ "text": text });
    let answer = world.posts.send((Method::POST, LOOKS), body).await;
    answer.status
}

#[tokio::test]
async fn pay_for_found_question() {
    let (world, source) = build_paid_world(100, 5).await;
    assert_eq!(send_look(&world, "Is DECAF good?").await, 202);
    world.wait_for_credits(88).await;
    let page = load_questions(&world.posts, "decaf").await;
    assert_eq!(page["look_credits"], 12);
    assert_eq!(page["total"], 2);
    let own = &page["own"][0];
    assert_eq!(
        (&own["text"], &own["state"]),
        (&json!("Is DECAF good?"), &json!("found"))
    );
    assert_eq!(page["topics"].as_array().unwrap().len(), 1);
    let asked = Some("Is DECAF good?".to_string());
    let tasks = source.tasks.lock().unwrap().clone();
    assert!(
        tasks.iter().all(|(product, _)| product == "coffee beans"),
        "{tasks:?}"
    );
    assert!(
        tasks.iter().any(|(_, question)| *question == asked),
        "{tasks:?}"
    );
    assert_eq!(send_look(&world, "is decaf  good?").await, 202);
    load_questions(&world.posts, "").await;
    world.wait_for_credits(88).await;
    assert_eq!(source.reads.load(Ordering::Relaxed), 2);
}

#[tokio::test]
async fn restore_credits_without_questions() {
    let (world, source) = build_paid_world(100, 5).await;
    source.is_silent.store(true, Ordering::Relaxed);
    assert_eq!(send_look(&world, "Decaf").await, 202);
    let page = load_questions(&world.posts, "").await;
    assert_eq!(page["own"][0]["state"], "empty");
    world.wait_for_credits(100).await;
    source.is_broken.store(true, Ordering::Relaxed);
    assert_eq!(send_look(&world, "Oat milk").await, 202);
    let page = load_questions(&world.posts, "").await;
    assert_eq!(page["own"][0]["state"], "failed");
    world.wait_for_credits(100).await;
}

#[tokio::test]
async fn take_nothing_after_limit() {
    let (world, _) = build_paid_world(100, 1).await;
    assert_eq!(send_look(&world, "Decaf").await, 202);
    let page = load_questions(&world.posts, "").await;
    assert_eq!(page["own"][0]["state"], "waiting");
    world.wait_for_credits(100).await;
    let (poor, source) = build_paid_world(11, 5).await;
    assert_eq!(
        send_look(&poor, "Decaf").await,
        StatusCode::PAYMENT_REQUIRED
    );
    assert_eq!(send_look(&poor, " ? ").await, StatusCode::BAD_REQUEST);
    let page = load_questions(&poor.posts, "").await;
    assert_eq!(page["own"], json!([]));
    assert_eq!(source.reads.load(Ordering::Relaxed), 1);
}

#[tokio::test]
async fn hide_and_show_question() {
    let (world, _) = build_world(5).await;
    let page = load_questions(&world, "").await;
    let path = format!(
        "/questions/{}/hidden",
        page["items"][0]["id"].as_str().unwrap()
    );
    let answer = world.send((Method::POST, &path), Value::Null).await;
    assert_eq!(answer.status, StatusCode::NO_CONTENT);
    let left = load_questions(&world, "").await;
    assert_eq!(left["total"], 1);
    assert_eq!(left["items"][0]["id"], page["items"][1]["id"]);
    let answer = world.send((Method::DELETE, &path), Value::Null).await;
    assert_eq!(answer.status, StatusCode::NO_CONTENT);
    assert_eq!(load_questions(&world, "").await["total"], 2);
}
