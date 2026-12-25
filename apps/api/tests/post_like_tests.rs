#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::post_world::PostWorld;
use kilat_core::domain::post_lesson::PostOpening;
use serde_json::{json, Value};
use uuid::Uuid;

const QUESTION: &str = "When were your beans roasted?";

async fn create_question(world: &PostWorld) -> Value {
    let post = world.create_post(json!({ "idea": "Fresh beans" })).await;
    let words = json!({ "first_line": QUESTION, "text": "Ours do.", "last_line": "" });
    let path = format!("/posts/{}/words", post["id"].as_str().unwrap());
    world.send((Method::PUT, &path), words).await.json
}

#[tokio::test]
async fn write_post_like_other() {
    let world = PostWorld::build().await;
    let liked = create_question(&world).await;
    world.writer.requests.lock().unwrap().clear();
    let post = world.create_post(json!({ "like_id": liked["id"] })).await;
    assert_eq!(post["like_id"], liked["id"]);
    assert_eq!(post["state"], "ready");
    let requests = world.writer.requests.lock().unwrap().clone();
    let examples = requests.iter().filter_map(|request| request.find_example());
    let lines: Vec<_> = examples
        .map(|example| (example.words.first_line.as_str(), example.opening))
        .collect();
    assert_eq!(lines, [(QUESTION, PostOpening::Question); 3]);
}

#[tokio::test]
async fn reject_missing_example() {
    let world = PostWorld::build().await;
    let send = |id: Value| world.send((Method::POST, "/posts"), json!({ "like_id": id }));
    let missing = send(json!(Uuid::new_v4())).await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    let liked = create_question(&world).await;
    let other = world
        .accounts
        .create_person_session("other@example.com")
        .await;
    let body = json!({ "like_id": liked["id"], "idea": "Fresh beans" });
    let call = (Method::POST, "/posts");
    let answer = world.accounts.send(call, Some(&other), body).await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND, "{}", answer.json);
}

#[tokio::test]
async fn write_post_with_opening() {
    let world = PostWorld::build().await;
    let send = |body: Value| world.send((Method::POST, "/posts"), body);
    let empty = send(json!({})).await;
    assert_eq!(empty.status, StatusCode::BAD_REQUEST);
    let wrong = send(json!({ "opening": "joke" })).await;
    assert!(wrong.status.is_client_error());
    let post = world.create_post(json!({ "opening": "number" })).await;
    assert_eq!(post["opening"], "number");
    assert_eq!(post["state"], "ready");
    let requests = world.writer.requests.lock().unwrap().clone();
    let example = requests[0].find_example().unwrap();
    assert_eq!(example.opening, PostOpening::Number);
    assert!(example.words.is_empty());
}
