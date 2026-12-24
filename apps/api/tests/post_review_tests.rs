#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::post_world::PostWorld;
use serde_json::{json, Value};

const ZONE: &str = "Europe/Berlin";

async fn write_words(world: &PostWorld, post: &Value, first_line: &str) -> Value {
    let words = json!({ "first_line": first_line, "text": "Ours do.", "last_line": "" });
    let path = format!("/posts/{}/words", post["id"].as_str().unwrap());
    world.send((Method::PUT, path.as_str()), words).await.json
}

async fn create_draft(world: &PostWorld, first_line: &str) -> Value {
    let post = world.create_post(json!({ "idea": "Fresh beans" })).await;
    write_words(world, &post, first_line).await
}

async fn read_review(world: &PostWorld) -> Value {
    let path = format!("/posts/review?time_zone={ZONE}");
    let answer = world.send((Method::GET, path.as_str()), Value::Null).await;
    assert_eq!(answer.status, StatusCode::OK);
    answer.json
}

fn build_plan(post: &Value, review: &Value) -> Value {
    json!({
        "words": post["words"], "image_key": post["product"]["image_key"],
        "places": review["places"], "time_zone": ZONE,
        "time": { "kind": "at", "date": review["time"]["date"], "time": review["time"]["time"] },
    })
}

#[tokio::test]
async fn save_two_plans() {
    let world = PostWorld::build().await;
    let first = create_draft(&world, "Fresh beans.").await;
    let second = create_draft(&world, "Beans of today.").await;
    let review = read_review(&world).await;
    assert_eq!(review["posts"].as_array().unwrap().len(), 2);
    assert_eq!(review["posts"][0]["id"], first["id"]);
    assert_eq!(review["places"], json!(["instagram"]));
    assert_eq!(review["time"]["day"], "tomorrow");
    let next = world.update_post(&first, ("review", build_plan(&first, &review)));
    let next = next.await.json;
    assert_eq!(next["posts"].as_array().unwrap().len(), 1);
    assert_eq!(next["posts"][0]["id"], second["id"]);
    assert_ne!(next["time"]["date"], review["time"]["date"]);
    let last = world.update_post(&second, ("review", build_plan(&second, &next)));
    assert_eq!(last.await.json["posts"], json!([]));
    let week = world.send((Method::GET, "/plan"), Value::Null).await.json;
    assert_eq!(week["days"][2]["planned"][0]["id"], second["id"]);
    assert_eq!(week["ready"], json!([]));
}

#[tokio::test]
async fn reject_changed_post() {
    let world = PostWorld::build().await;
    let old = create_draft(&world, "Fresh beans.").await;
    let new = write_words(&world, &old, "Beans of today.").await;
    let review = read_review(&world).await;
    let plan = build_plan(&old, &review);
    let answer = world.update_post(&old, ("review", plan)).await;
    assert_eq!(answer.status, StatusCode::CONFLICT);
    assert_eq!(read_review(&world).await["posts"][0]["plan"], Value::Null);
    let answer = world.update_post(&new, ("review", build_plan(&new, &review)));
    assert_eq!(answer.await.status, StatusCode::OK);
    let changed = write_words(&world, &new, "One more change.").await;
    assert_eq!(changed["plan"]["places"], json!(["instagram"]));
    assert_eq!(read_review(&world).await["posts"], json!([]));
    let path = format!("/posts/{}/plan", new["id"].as_str().unwrap());
    let call = (Method::DELETE, path.as_str());
    world.send(call, Value::Null).await;
    let review = read_review(&world).await;
    assert_eq!(review["posts"][0]["id"], new["id"]);
}

#[tokio::test]
async fn reject_open_sentence() {
    let world = PostWorld::build().await;
    let post = create_draft(&world, "Take one bag for $99.").await;
    let review = read_review(&world).await;
    assert_eq!(review["posts"][0]["claims"].as_array().unwrap().len(), 1);
    let answer = world.update_post(&post, ("review", build_plan(&post, &review)));
    assert_eq!(answer.await.status, StatusCode::BAD_REQUEST);
}
