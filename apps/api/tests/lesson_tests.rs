#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use chrono::{DateTime, Duration, Utc};
use common::post_world::PostWorld;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_port::{PostDraft, PostRepository};
use serde_json::{json, Value};
use uuid::Uuid;

const QUESTION: &str = "When were your beans roasted?";
const PLAIN: &str = "Our new white mug";

async fn find_owner(world: &PostWorld) -> Uuid {
    let (_, token) = world.cookie.split_once('=').unwrap();
    let service = &world.accounts.state.accounts.service;
    let found = service.find_session(token).await.unwrap();
    found.unwrap().tenant.id
}

async fn create_out(world: &PostWorld, line: &str, posted_at: DateTime<Utc>) -> Uuid {
    let owner = find_owner(world).await;
    let draft = PostDraft {
        idea: Some("Fresh beans".to_string()),
        theme: None,
        question_id: None,
        language: "en".to_string(),
        ..PostDraft::default()
    };
    let post = world.posts.create_post(owner, &draft).await.unwrap();
    let mut row = serde_json::to_value(&post).unwrap();
    row["state"] = json!("ready");
    row["words"] = json!({ "first_line": line, "text": "Ours do.", "last_line": "" });
    row["posted"] = json!([{ "place": "instagram", "posted_at": posted_at }]);
    let post: Post = serde_json::from_value(row).unwrap();
    world.posts.save_post(&post).await.unwrap();
    post.id
}

async fn load_results(world: &PostWorld) -> Value {
    let answer = world
        .send((Method::GET, "/results?max=20"), Value::Null)
        .await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
    answer.json
}

#[tokio::test]
async fn show_lesson_of_results() {
    let world = PostWorld::build().await;
    let posted_at = Utc::now() - Duration::days(3);
    for line in [PLAIN, QUESTION].repeat(5) {
        create_out(&world, line, posted_at).await;
    }
    let page = load_results(&world).await;
    assert_eq!(page["lesson"], Value::Null);
    for row in page["rows"].as_array().unwrap() {
        let is_question = row["title"].as_str().unwrap().contains('?');
        let views = if is_question { 2_000 } else { 1_000 };
        let path = format!(
            "/results/{}/{}",
            row["post_id"].as_str().unwrap(),
            row["turn"].as_str().unwrap()
        );
        let saved = world
            .send((Method::PUT, &path), json!({ "views": views }))
            .await;
        assert_eq!(saved.status, StatusCode::OK, "{}", saved.json);
    }
    let lesson = load_results(&world).await["lesson"].clone();
    assert_eq!(lesson["opening"], "question");
    assert_eq!(
        (&lesson["count"], &lesson["total"]),
        (&json!(5), &json!(10))
    );
    assert_eq!(lesson["percent"], 200);
    assert!(lesson["example_id"].is_string());
}
