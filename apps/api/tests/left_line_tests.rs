#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use chrono::Utc;
use common::post_world::PostWorld;
use kilat_core::domain::card_color::CardColor;
use kilat_core::domain::carousel::{CardWords, Carousel};
use kilat_core::domain::post::Post;
use kilat_core::domain::post_port::PostRepository;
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
    let left = json!({ "words": ["most bags"], "lines": ["text"], "pictures": [] });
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
async fn reject_new_sentence() {
    let (world, post) = build_marked().await;
    let longer = "We write the day on it. Ours do. Come in today.";
    let texts = vec![longer.to_string(); 3];
    *world.writer.short_texts.lock().unwrap() = texts;
    let (_, same) = write_line(&world, &post).await;
    assert_eq!(same["words"], post["words"]);
    assert!(same["problem"].is_string());
}

#[tokio::test]
async fn accept_word_in_post() {
    let (world, post) = build_marked().await;
    let accepted = world
        .update_post(&post, ("left-words", json!({ "words": ["most bags"] })))
        .await;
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

async fn add_cards(world: &PostWorld, post: &Value) {
    let mut post: Post = serde_json::from_value(post.clone()).unwrap();
    let color = CardColor {
        name: "Black".into(),
        color: "#000000".into(),
    };
    let words = ["Fresh beans", "We roast on Monday", "Ours do"].map(|large| CardWords {
        large: large.into(),
        small: String::new(),
    });
    let carousel = Carousel::start(None, ("Harbor", vec![color]), Utc::now());
    post.carousel = Some(carousel.build_written(words.to_vec()));
    post.claims = Vec::new();
    world.posts.save_post(&post).await.unwrap();
}

#[tokio::test]
async fn find_words_on_pictures() {
    let world = PostWorld::build().await;
    save_left_out(&world, "monday").await;
    let post = world.create_post(json!({ "idea": "Fresh" })).await;
    add_cards(&world, &post).await;
    let picture = json!([{ "place": 1, "words": ["monday"] }]);
    let left = load_left(&world, &post).await;
    assert_eq!((&left["words"], &left["pictures"]), (&json!([]), &picture));
    for (words, count) in [(json!(["other"]), 1), (json!(["monday"]), 0)] {
        let body = json!({ "words": words });
        world.update_post(&post, ("left-words", body)).await;
        let left = load_left(&world, &post).await;
        assert_eq!(left["pictures"].as_array().unwrap().len(), count);
    }
}

#[tokio::test]
async fn accept_own_picture_words() {
    let world = PostWorld::build().await;
    save_left_out(&world, "sunday").await;
    let post = world.create_post(json!({ "idea": "Fresh" })).await;
    add_cards(&world, &post).await;
    let id = post["id"].as_str().unwrap();
    let mut cards = world.wait_for_post(id).await["carousel"]["cards"].clone();
    cards[1]["large"] = json!("Closed on Sunday");
    let path = format!("/posts/{id}/carousel");
    let body =
        json!({ "cards": cards, "proof": { "sentence": "Closed on Sunday", "choice": "true" } });
    let saved = world.send((Method::PUT, &path), body).await;
    assert_eq!(saved.json["claim"], Value::Null, "{}", saved.json);
    let kept = &saved.json["post"]["kept_words"];
    assert_eq!(kept, &json!(["sunday"]));
    assert_eq!(load_left(&world, &post).await["pictures"], json!([]));
}
