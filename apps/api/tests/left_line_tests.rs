#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::post_world::PostWorld;
use serde_json::{json, Value};

const OWN: &str = "Most bags do not say it. Ours do.";

async fn save_left_out(world: &PostWorld, part: &str) {
    let brand = json!({
        "step": "done", "name": "Harbor", "offer": "Coffee", "product_types": ["Coffee beans"],
        "left_out": [part]
    });
    let answer = world.send((Method::PUT, "/brand"), brand).await;
    assert_eq!(answer.status, StatusCode::OK);
}

async fn load_left(world: &PostWorld, post: &Value) -> Value {
    let path = format!("/posts/{}/left-words", post["id"].as_str().unwrap());
    world.send((Method::GET, &path), Value::Null).await.json
}

async fn build_marked() -> (PostWorld, Value) {
    let world = PostWorld::build().await;
    save_left_out(&world, "most bags").await;
    let post = world.create_post(json!({ "idea": "Fresh" })).await;
    let left = json!({ "words": ["most bags"], "lines": ["text"] });
    assert_eq!(load_left(&world, &post).await, left);
    (world, post)
}

async fn write_line(world: &PostWorld, post: &Value) -> (StatusCode, Value) {
    let body = json!({ "change": "line" });
    let answer = world.update_post(post, ("changes", body)).await;
    let id = post["id"].as_str().unwrap();
    (answer.status, world.wait_for_post(id).await)
}

#[tokio::test]
async fn write_line_for_free() {
    let (world, post) = build_marked().await;
    let text = "We write the day on it. Never that.".to_string();
    world.writer.short_texts.lock().unwrap().push(text);
    let (status, changed) = write_line(&world, &post).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(changed["words"]["text"], "We write the day on it. Ours do.");
    assert_eq!(changed["words"]["first_line"], post["words"]["first_line"]);
    assert_eq!(changed["changes_left"], post["changes_left"]);
    let last = world.writer.requests.lock().unwrap().pop().unwrap();
    assert_eq!(last.found_words, ["most bags"]);
    assert_eq!(load_left(&world, &post).await["words"], json!([]));
    let (status, _) = write_line(&world, &post).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn restore_after_failed_line() {
    let (world, post) = build_marked().await;
    let (_, same) = write_line(&world, &post).await;
    assert_eq!(
        (&same["words"], &same["state"]),
        (&post["words"], &json!("ready"))
    );
    assert!(same["problem"].is_string());
    assert_eq!(load_left(&world, &post).await["lines"], json!(["text"]));
}

#[tokio::test]
async fn accept_word_in_post() {
    let (world, post) = build_marked().await;
    let accepted = world.update_post(&post, ("left-words", json!({}))).await;
    assert_eq!(accepted.json["words"], post["words"]);
    assert_eq!(load_left(&world, &post).await["words"], json!([]));
    let body = json!({ "change": "shorter" });
    world.update_post(&post, ("changes", body)).await;
    world.wait_for_post(post["id"].as_str().unwrap()).await;
    assert_eq!(load_left(&world, &post).await["words"], json!([]));
    let last = world.writer.requests.lock().unwrap().pop().unwrap();
    assert!(last.left_out.is_empty());
}

#[tokio::test]
async fn accept_own_words() {
    let world = PostWorld::build().await;
    save_left_out(&world, "cheap").await;
    let post = world.create_post(json!({ "idea": "Fresh" })).await;
    let path = format!("/posts/{}/words", post["id"].as_str().unwrap());
    let words = json!({ "first_line": "Good and cheap", "text": OWN, "last_line": "" });
    let saved = world.send((Method::PUT, &path), words).await;
    assert_eq!(saved.status, StatusCode::OK);
    assert_eq!(load_left(&world, &post).await["words"], json!([]));
}
