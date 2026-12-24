#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::Method;
use chrono::{Duration, Utc};
use common::post_world::PostWorld;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_port::PostRepository;
use serde_json::{json, Value};

async fn create_draft(world: &PostWorld, first_line: &str) -> Value {
    let post = world.create_post(json!({ "idea": "Fresh beans" })).await;
    let words = json!({ "first_line": first_line, "text": "Ours do.", "last_line": "" });
    let path = format!("/posts/{}/words", post["id"].as_str().unwrap());
    world.send((Method::PUT, path.as_str()), words).await.json
}

async fn list_tasks(world: &PostWorld) -> Vec<(String, String)> {
    let answer = world.send((Method::GET, "/posts/waiting"), Value::Null);
    let rows = answer.await.json;
    let read = |value: &Value| value.as_str().unwrap().to_string();
    let rows = rows.as_array().unwrap().iter();
    rows.map(|row| {
        (
            read(&row["task"]),
            read(&row["post"]["words"]["first_line"]),
        )
    })
    .collect()
}

fn build_rows(rows: &[(&str, &str)]) -> Vec<(String, String)> {
    let rows = rows.iter();
    rows.map(|(task, line)| ((*task).to_string(), (*line).to_string()))
        .collect()
}

#[tokio::test]
async fn hide_solved_posts() {
    let world = PostWorld::build().await;
    assert_eq!(list_tasks(&world).await, []);
    let first = create_draft(&world, "Fresh beans").await;
    let second = create_draft(&world, "Beans of today").await;
    let ready = [("plan", "Fresh beans"), ("plan", "Beans of today")];
    assert_eq!(list_tasks(&world).await, build_rows(&ready));
    let plan = json!({ "places": ["instagram"], "time_zone": "UTC" });
    let planned = world.update_post(&second, ("plan", plan)).await.json;
    assert_eq!(list_tasks(&world).await, build_rows(&ready[..1]));
    let mut post: Post = serde_json::from_value(planned).unwrap();
    post.plan.as_mut().unwrap().goes_out_at = Utc::now() - Duration::minutes(1);
    world.posts.save_post(&post).await.unwrap();
    let due = [("send", "Beans of today"), ("plan", "Fresh beans")];
    assert_eq!(list_tasks(&world).await, build_rows(&due));
    let posted = json!({ "place": "instagram" });
    world.update_post(&second, ("posted", posted)).await;
    world.update_post(&first, ("used", json!({}))).await;
    assert_eq!(list_tasks(&world).await, []);
}
