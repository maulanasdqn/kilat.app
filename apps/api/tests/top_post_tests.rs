#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use chrono::{Duration, Utc};
use common::post_world::PostWorld;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_port::{PostDraft, PostRepository};
use serde_json::{json, Value};
use uuid::Uuid;

async fn read_group(world: &PostWorld, query: &str) -> Value {
    let path = format!("/posts/groups?max=20&{query}");
    let answer = world.send((Method::GET, &path), Value::Null).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
    answer.json
}

async fn create_out(world: &PostWorld, line: &str) -> Post {
    let (_, token) = world.cookie.split_once('=').unwrap();
    let service = &world.accounts.state.accounts.service;
    let owner = service
        .find_session(token)
        .await
        .unwrap()
        .unwrap()
        .tenant
        .id;
    let draft = PostDraft {
        idea: Some("Fresh beans".to_string()),
        language: "en".to_string(),
        ..PostDraft::default()
    };
    let post = world.posts.create_post(owner, &draft).await.unwrap();
    let mut row = serde_json::to_value(&post).unwrap();
    let posted_at = Utc::now() - Duration::days(3);
    row["state"] = json!("ready");
    row["words"] = json!({ "first_line": line, "text": "Ours do.", "last_line": "" });
    row["posted"] = json!([{ "place": "instagram", "posted_at": posted_at }]);
    let post: Post = serde_json::from_value(row).unwrap();
    world.posts.save_post(&post).await.unwrap();
    post
}

async fn save_views(world: &PostWorld, (line, views): (&str, i64)) -> Uuid {
    let post = create_out(world, line).await;
    let path = format!("/results/{}/{}", post.id, post.posted[0].build_turn());
    let saved = world.send((Method::PUT, &path), json!({ "views": views }));
    let saved = saved.await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.json);
    post.id
}

#[tokio::test]
async fn show_top_posts() {
    let world = PostWorld::build().await;
    for row in [("One", 10), ("Two", 50), ("Three", 30), ("Four", 20)] {
        save_views(&world, row).await;
    }
    let few = read_group(&world, "group=went_out").await;
    assert_eq!(few["top"], json!([]));
    save_views(&world, ("Five", 40)).await;
    let page = read_group(&world, "group=went_out").await;
    let rows = page["top"].as_array().unwrap().iter();
    let rows: Vec<_> = rows
        .map(|row| {
            (
                row["words"]["first_line"].clone(),
                row["top"]["views"].clone(),
            )
        })
        .collect();
    let wanted = [("Two", 50), ("Five", 40), ("Three", 30)];
    assert_eq!(
        rows,
        wanted.map(|(line, views)| (json!(line), json!(views)))
    );
    assert_eq!(page["top"][0]["top"]["place"], "instagram");
    assert_eq!(page["posts"].as_array().unwrap().len(), 5);
    for query in ["group=went_out&q=Two", "group=ready"] {
        assert_eq!(read_group(&world, query).await["top"], json!([]));
    }
}
