#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use chrono::{Duration, Utc};
use common::post_world::PostWorld;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_port::PostRepository;
use serde_json::{json, Value};

async fn build_due_post(world: &PostWorld) -> Value {
    let post = world.create_post(json!({ "idea": "Fresh beans" })).await;
    let words = json!({ "first_line": "Fresh beans.", "text": "Ours do.", "last_line": "" });
    let path = format!("/posts/{}/words", post["id"].as_str().unwrap());
    world.send((Method::PUT, path.as_str()), words).await;
    let plan = json!({ "places": ["instagram", "facebook"], "time_zone": "America/New_York" });
    let planned = world.update_post(&post, ("plan", plan)).await.json;
    let mut post: Post = serde_json::from_value(planned.clone()).unwrap();
    post.created_at = Utc::now() - Duration::days(9);
    post.plan.as_mut().unwrap().goes_out_at = Utc::now() - Duration::minutes(5);
    post.product.price_read_at = None;
    world.posts.save_post(&post).await.unwrap();
    planned
}

async fn save_day(world: &PostWorld, post: &Value, (row, day): (&Value, Value)) -> Value {
    let body = json!({ "place": row["place"], "posted_at": row["posted_at"], "day": day });
    let path = format!("/posts/{}/posted", post["id"].as_str().unwrap());
    let answer = world.send((Method::PUT, path.as_str()), body).await;
    json!({ "status": answer.status.as_u16(), "post": answer.json })
}

async fn read_page(world: &PostWorld, path: &str) -> Value {
    world.send((Method::GET, path), Value::Null).await.json
}

async fn list_result_turns(world: &PostWorld) -> Vec<String> {
    let page = read_page(world, "/results?max=20").await;
    let rows = page["rows"].as_array().unwrap().iter();
    let mut turns: Vec<String> = rows.map(|row| row["turn"].to_string()).collect();
    turns.sort();
    turns
}

async fn save_both(world: &PostWorld, post: &Value) -> Value {
    let mut last = Value::Null;
    for place in ["instagram", "facebook"] {
        let body = json!({ "place": place });
        last = world.update_post(post, ("posted", body)).await.json;
    }
    last
}

#[tokio::test]
async fn show_places_of_plan() {
    let world = PostWorld::build().await;
    let post = build_due_post(&world).await;
    let body = json!({ "place": "instagram" });
    let first = world.update_post(&post, ("posted", body)).await.json;
    assert_eq!(first["round"][0]["place"], json!("instagram"));
    assert_eq!(first["round"][0]["local"]["day"], json!("today"));
    let row = &first["round"][0];
    let open = save_day(&world, &post, (row, json!({ "kind": "not_yet" }))).await;
    assert_eq!(open["post"]["round"], json!([]));
    let places = json!(["instagram", "facebook"]);
    assert_eq!(open["post"]["plan"]["places"], places);
    let last = save_both(&world, &post).await;
    assert_eq!(last["round"].as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn update_posted_day() {
    let world = PostWorld::build().await;
    let post = build_due_post(&world).await;
    let last = save_both(&world, &post).await;
    let turns = list_result_turns(&world).await;
    assert_eq!(turns.len(), 2);
    let row = &last["round"][1];
    let changed = save_day(&world, &post, (row, json!({ "kind": "yesterday" }))).await;
    assert_eq!(changed["post"]["round"][1]["local"]["day"], "yesterday");
    let week = read_page(&world, "/plan").await;
    let today = &week["days"][0]["posted"];
    assert_eq!(today.as_array().unwrap().len(), 1);
    assert_eq!(today[0]["posted_at"], last["round"][0]["posted_at"]);
    let week = read_page(&world, "/plan?week=-1").await;
    let old = &week["days"][6]["posted"][0];
    assert_eq!((&old["place"], &old["time"]), (&row["place"], &Value::Null));
    assert_eq!(list_result_turns(&world).await, turns);
}

#[tokio::test]
async fn show_place_again() {
    let world = PostWorld::build().await;
    let post = build_due_post(&world).await;
    let last = save_both(&world, &post).await;
    assert_eq!(last["plan"], Value::Null);
    let row = &last["round"][1];
    let late = json!({ "kind": "on", "date": "2099-01-01" });
    let late = save_day(&world, &post, (row, late)).await;
    assert_eq!(late["status"], StatusCode::BAD_REQUEST.as_u16());
    for _ in 0..2 {
        let open = save_day(&world, &post, (row, json!({ "kind": "not_yet" }))).await;
        assert_eq!(open["post"]["plan"]["places"], json!(["facebook"]));
        assert_eq!(open["post"]["is_due"], json!(true));
    }
    let week = read_page(&world, "/plan").await;
    assert_eq!(week["due"][0]["id"], post["id"]);
}

#[tokio::test]
async fn hold_first_posted_day() {
    let world = PostWorld::build().await;
    let post = build_due_post(&world).await;
    let first = save_both(&world, &post).await["posted"].clone();
    let plan = json!({ "places": ["instagram"], "time_zone": "America/New_York",
        "time": { "kind": "tomorrow" } });
    let planned = world.update_post(&post, ("plan", plan)).await.json;
    assert_eq!(planned["posted"], first, "{planned}");
    let mut saved: Post = serde_json::from_value(planned).unwrap();
    saved.plan.as_mut().unwrap().goes_out_at = Utc::now() - Duration::minutes(1);
    world.posts.save_post(&saved).await.unwrap();
    let body = json!({ "place": "instagram" });
    let last = world.update_post(&post, ("posted", body)).await.json;
    let rows = last["posted"].as_array().unwrap();
    assert_eq!(
        (rows.len(), &rows[..2]),
        (3, first.as_array().unwrap().as_slice())
    );
    assert_eq!(list_result_turns(&world).await.len(), 3);
}
