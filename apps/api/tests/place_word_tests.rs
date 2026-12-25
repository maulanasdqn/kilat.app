#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use std::sync::atomic::Ordering;

use axum::http::{Method, StatusCode};
use common::account_world::Answer;
use common::post_world::PostWorld;
use serde_json::{json, Value};

async fn save_long_post(world: &PostWorld) -> Value {
    let post = world.create_post(json!({ "idea": "Fresh beans" })).await;
    let text = "We roast whole beans in small lots. ".repeat(10);
    let words = json!({ "first_line": "Fresh beans.", "text": text, "last_line": "" });
    let path = format!("/posts/{}/words", post["id"].as_str().unwrap());
    world.send((Method::PUT, path.as_str()), words).await.json
}

async fn save_words(world: &PostWorld, post: &Value, text: &str) -> Answer {
    let path = format!("/posts/{}/places/x/words", post["id"].as_str().unwrap());
    let call = (Method::PUT, path.as_str());
    world.send(call, json!({ "text": text })).await
}

#[tokio::test]
async fn write_words_for_one_place() {
    let world = PostWorld::build().await;
    let post = save_long_post(&world).await;
    let long = "We roast. ".repeat(40);
    let texts = vec!["Ours do.".into(), "Most bags do not.".into(), long];
    *world.writer.short_texts.lock().unwrap() = texts;
    let answer = world
        .update_post(&post, ("places/x/short", Value::Null))
        .await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
    let row = &answer.json["place_words"][0];
    assert_eq!(row["place"], "x");
    assert_eq!(row["words"]["text"], "Ours do.");
    assert_eq!(answer.json["words"], post["words"]);
    let left = |post: &Value| post["changes_left"].as_i64().unwrap();
    assert_eq!(left(&answer.json), left(&post) - 1);
    let path = format!("/posts/{}/words", post["id"].as_str().unwrap());
    let words = json!({ "first_line": "New beans.", "text": "Ours do.", "last_line": "" });
    let changed = world.send((Method::PUT, path.as_str()), words).await;
    assert_eq!(changed.json["place_words"], json!([]));
}

#[tokio::test]
async fn show_failed_short_words() {
    let world = PostWorld::build().await;
    let post = save_long_post(&world).await;
    let texts = vec!["Most bags do not.".to_string(); 3];
    *world.writer.short_texts.lock().unwrap() = texts;
    let answer = world
        .update_post(&post, ("places/x/short", Value::Null))
        .await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    let text = answer.json["error"].as_str().unwrap();
    assert!(text.contains("Write your own words for X"), "{text}");
    world.writer.is_broken.store(true, Ordering::Relaxed);
    let answer = world
        .update_post(&post, ("places/x/short", Value::Null))
        .await;
    assert_eq!(answer.status, StatusCode::BAD_GATEWAY);
    let text = answer.json["error"].as_str().unwrap();
    assert!(text.contains("Try again"), "{text}");
}

#[tokio::test]
async fn save_own_place_words() {
    let world = PostWorld::build().await;
    let post = save_long_post(&world).await;
    let saved = save_words(&world, &post, "Fresh beans.\n\nOurs do.").await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.json);
    let words = &saved.json["place_words"][0]["words"]["text"];
    assert_eq!(words, "Fresh beans.\n\nOurs do.");
    for (text, part) in [
        ("a".repeat(281), "Your text has 281"),
        ("We won 7 prizes.".to_string(), "We won 7 prizes."),
        ("  ".to_string(), "Write your words"),
    ] {
        let answer = save_words(&world, &post, &text).await;
        assert_eq!(answer.status, StatusCode::BAD_REQUEST);
        let error = answer.json["error"].as_str().unwrap();
        assert!(error.contains(part), "{error}");
    }
}
