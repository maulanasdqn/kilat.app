#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::post_world::PostWorld;
use serde_json::{json, Value};

async fn read_group(world: &PostWorld, query: &str) -> Value {
    let path = format!("/posts/groups?{query}");
    let answer = world.send((Method::GET, &path), Value::Null).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
    answer.json
}

async fn create_ready(world: &PostWorld, line: &str) -> Value {
    let post = world.create_post(json!({ "idea": "Fresh beans" })).await;
    let words = json!({ "first_line": line, "text": "Ours do.", "last_line": "" });
    let path = format!("/posts/{}/words", post["id"].as_str().unwrap());
    world.send((Method::PUT, &path), words).await.json
}

#[tokio::test]
async fn show_groups_of_posts() {
    let world = PostWorld::build().await;
    let empty = read_group(&world, "max=20").await;
    assert_eq!(
        (&empty["group"], &empty["posts"]),
        (&json!("ready"), &json!([]))
    );
    let first = create_ready(&world, "First beans").await;
    let plan = json!({ "places": ["linkedin", "x"], "time_zone": "UTC" });
    let planned = world.update_post(&first, ("plan", plan.clone())).await;
    assert_eq!(planned.status, StatusCode::OK, "{}", planned.json);
    assert_eq!(read_group(&world, "max=20").await["group"], "planned");
    for place in ["linkedin", "x"] {
        let body = json!({ "place": place });
        world.update_post(&first, ("posted", body)).await;
    }
    let out = read_group(&world, "max=20").await;
    assert_eq!(out["group"], "went_out");
    assert_eq!(
        out["posts"][0]["went_out"]["places"],
        json!(["linkedin", "x"])
    );
    let again = world.update_post(&first, ("plan", plan)).await;
    assert_eq!(again.status, StatusCode::OK, "{}", again.json);
    let again = read_group(&world, "group=planned&max=20").await;
    assert_eq!(again["posts"][0]["posted"].as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn count_more_posts() {
    let world = PostWorld::build().await;
    for line in ["First beans", "Second beans", "Fresh tea"] {
        create_ready(&world, line).await;
    }
    let part = read_group(&world, "group=all&max=2").await;
    assert_eq!(
        (part["posts"].as_array().unwrap().len(), &part["has_more"]),
        (2, &json!(true))
    );
    assert_eq!(
        part["counts"],
        json!({ "ready": 3, "failed": 0, "planned": 0, "went_out": 0 })
    );
    assert_eq!(part["posts"][0]["words"]["first_line"], "Fresh tea");
    let found = read_group(&world, "q=BEANS&max=20").await;
    assert_eq!(
        (&found["counts"]["ready"], &found["has_more"]),
        (&json!(2), &json!(false))
    );
}
