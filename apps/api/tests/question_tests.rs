#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use std::sync::atomic::Ordering;
use std::time::Duration;

use axum::http::{Method, StatusCode};
use chrono::Utc;
use common::post_world::PostWorld;
use common::question_world::{build_quiet_world, build_world, load_questions};
use kilat_api::http::marketing::questions::looks::run_question_turn;
use serde_json::{json, Value};

#[tokio::test]
async fn show_questions_of_brand() {
    let (world, source) = build_world(5).await;
    let page = load_questions(&world, "").await;
    let items = page["items"].as_array().unwrap();
    assert_eq!(items[0]["text"], "How long do beans stay fresh?");
    assert_eq!(
        (&items[0]["asks"], &items[0]["answer"]),
        (&json!(1), &Value::Null)
    );
    assert_eq!(items[1]["asks"], 3);
    assert_eq!(
        items[1]["places"][0]["comments"].as_array().unwrap().len(),
        2
    );
    assert_eq!(items[1]["answer"]["channel"], "large channel");
    assert_eq!(load_questions(&world, "GRIND").await["total"], 1);
    assert_eq!(source.reads.load(Ordering::Relaxed), 1);
    let answer = world.send((Method::GET, "/account"), Value::Null).await;
    assert_eq!(answer.json["questions"], "open");
}

#[tokio::test]
async fn start_questions_with_brand() {
    let (_world, source) = build_world(5).await;
    for _ in 0..200 {
        if source.reads.load(Ordering::Relaxed) > 0 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(source.reads.load(Ordering::Relaxed), 1);
}

#[tokio::test]
async fn show_shorter_words() {
    let (world, _) = build_world(5).await;
    let page = load_questions(&world, "fresh%20beans%20340").await;
    assert_eq!(
        (&page["total"], &page["topics"][0]["videos"]),
        (&json!(0), &json!(2))
    );
    let first = &page["wider"][0];
    assert_eq!(
        (&first["word"], &first["questions"]),
        (&json!("fresh beans"), &json!(1))
    );
    let page = load_questions(&world, "beans").await;
    assert_eq!(page["wider"], json!([]));
    assert_eq!(page["topics"][0]["questions"], 2);
}

#[tokio::test]
async fn count_unseen_questions() {
    let (world, _) = build_quiet_world(5).await;
    let load = || world.send((Method::GET, "/questions/waiting"), Value::Null);
    assert_eq!(load().await.json["count"], 0);
    run_question_turn(&world.accounts.state, Utc::now())
        .await
        .unwrap();
    assert_eq!(load().await.json["count"], 2);
    load_questions(&world, "").await;
    assert_eq!(load().await.json["count"], 0);
}

#[tokio::test]
async fn write_post_for_question() {
    let (world, _) = build_world(5).await;
    let page = load_questions(&world, "").await;
    let id = &page["items"][0]["id"];
    let post = world.create_post(json!({ "question_id": id })).await;
    let request = world.writer.requests.lock().unwrap()[0].clone();
    assert_eq!(
        request.question.as_deref(),
        Some("How long do beans stay fresh?")
    );
    assert_eq!(request.theme, None);
    let page = load_questions(&world, "").await;
    assert_eq!(page["items"][0]["post"]["id"], post["id"]);
    assert_eq!(page["items"][1]["post"], Value::Null);
    let path = format!("/questions/{}", id.as_str().unwrap());
    let one = world.send((Method::GET, &path), Value::Null).await;
    assert_eq!(one.json["post"]["id"], post["id"]);
    let missing = json!({ "question_id": uuid::Uuid::new_v4() });
    let answer = world.send((Method::POST, "/posts"), missing).await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn show_empty_list_reason() {
    let (world, source) = build_quiet_world(5).await;
    source.is_broken.store(true, Ordering::Relaxed);
    let page = load_questions(&world, "").await;
    assert_eq!(page["topics"][0]["state"], "failed");
    let (world, source) = build_quiet_world(5).await;
    source.is_silent.store(true, Ordering::Relaxed);
    let page = load_questions(&world, "").await;
    assert_eq!(page["topics"][0]["state"], "empty");
    let (world, source) = build_quiet_world(0).await;
    let page = load_questions(&world, "").await;
    assert_eq!(page["topics"][0]["state"], "waiting");
    assert_eq!(source.reads.load(Ordering::Relaxed), 0);
}

#[tokio::test]
async fn save_looks_for_visits() {
    let (world, source) = build_quiet_world(4).await;
    let slots = &world.accounts.state.marketing.brand_state.searches;
    let key = format!("questions:{}", Utc::now().date_naive());
    for _ in 0..3 {
        assert!(slots.try_take_slot(&key, 3).await.unwrap());
    }
    run_question_turn(&world.accounts.state, Utc::now())
        .await
        .unwrap();
    assert_eq!(source.reads.load(Ordering::Relaxed), 0);
}

#[tokio::test]
async fn read_once_each_night() {
    let (world, source) = build_quiet_world(5).await;
    let state = &world.accounts.state;
    run_question_turn(state, Utc::now()).await.unwrap();
    run_question_turn(state, Utc::now()).await.unwrap();
    assert_eq!(source.reads.load(Ordering::Relaxed), 1);
    assert_eq!(load_questions(&world, "").await["total"], 2);
}

#[tokio::test]
async fn hide_questions_without_source() {
    let world = PostWorld::build().await;
    let answer = world.send((Method::GET, "/questions"), Value::Null).await;
    assert_eq!(answer.status, StatusCode::SERVICE_UNAVAILABLE);
    let answer = world.send((Method::GET, "/account"), Value::Null).await;
    assert_eq!(answer.json["questions"], "closed");
}
