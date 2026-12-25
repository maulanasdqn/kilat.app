#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::post_world::PostWorld;
use kilat_core::domain::media::MediaObject;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_port::PostRepository;
use serde_json::{json, Value};

const KEY: &str = "images/moved";

async fn build_moved_post(world: &PostWorld, is_fixed: bool) -> Value {
    let mut post = world.create_post(json!({ "idea": "Fresh beans" })).await;
    post["claims"] = json!([]);
    post["words"] = json!({ "first_line": "", "text": "Most bags say 900 g.", "last_line": "" });
    post["moved"] = json!({
        "kind": "linkedin", "is_fixed": is_fixed, "files": [{ "key": KEY, "name": "picture.png" }],
    });
    let moved: Post = serde_json::from_value(post.clone()).unwrap();
    world.posts.save_post(&moved).await.unwrap();
    post
}

async fn save_words(world: &PostWorld, post: &Value, text: &str) -> (StatusCode, Value) {
    let path = format!("/posts/{}/words", post["id"].as_str().unwrap());
    let words = json!({ "first_line": "", "text": text, "last_line": "" });
    let answer = world.send((Method::PUT, &path), words).await;
    (answer.status, answer.json)
}

#[tokio::test]
async fn update_moved_words() {
    let world = PostWorld::build().await;
    let post = build_moved_post(&world, false).await;
    let text = "Most bags say 900 g. We sold 800 bags last week.";
    let (status, saved) = save_words(&world, &post, text).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let claims = saved["claims"].as_array().unwrap();
    assert_eq!(claims.len(), 1, "{saved}");
    assert_eq!(claims[0]["sentence"], "We sold 800 bags last week.");
    assert_eq!(saved["changes_left"], 0);
    let (status, _) = save_words(&world, &post, "  ").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn reject_change_of_moved() {
    let world = PostWorld::build().await;
    let post = build_moved_post(&world, true).await;
    let (status, _) = save_words(&world, &post, "Fresh beans").await;
    assert_eq!(status, StatusCode::CONFLICT);
    let body = json!({ "change": "shorter" });
    let answer = world.update_post(&post, ("changes", body)).await;
    assert_eq!(answer.status, StatusCode::CONFLICT, "{}", answer.json);
}

#[tokio::test]
async fn read_file_of_moved() {
    let world = PostWorld::build().await;
    let post = build_moved_post(&world, true).await;
    let media = &world.accounts.state.marketing.media;
    let object = MediaObject {
        bytes: b"picture".to_vec(),
        content_type: "image/png".to_string(),
    };
    media.save_object(KEY, &object).await.unwrap();
    let path = |place: usize| format!("/posts/{}/files/{place}", post["id"].as_str().unwrap());
    let found = world.send((Method::GET, &path(0)), Value::Null).await;
    assert_eq!(found.status, StatusCode::OK);
    let missing = world.send((Method::GET, &path(1)), Value::Null).await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    let accounts = &world.accounts;
    let other = accounts.create_person_session("other@example.com").await;
    let call = (Method::GET, path(0));
    let hidden = accounts
        .send((call.0, &call.1), Some(&other), Value::Null)
        .await;
    assert_eq!(hidden.status, StatusCode::NOT_FOUND);
}
