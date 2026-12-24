#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use chrono::{Duration, Utc};
use common::post_world::PostWorld;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_port::PostRepository;
use serde_json::{json, Value};

const ZONE: &str = "America/New_York";

async fn build_ready_post(world: &PostWorld, last_line: &str) -> Value {
    let post = world.create_post(json!({ "idea": "Fresh beans" })).await;
    let words = json!({ "first_line": "Fresh beans.", "text": "Ours do.", "last_line": last_line });
    let path = format!("/posts/{}/words", post["id"].as_str().unwrap());
    world.send((Method::PUT, path.as_str()), words).await.json
}

fn build_plan(places: &Value) -> Value {
    json!({ "places": places, "time_zone": ZONE })
}

async fn save_due(world: &PostWorld, planned: &Value, minutes: i64) {
    let mut post: Post = serde_json::from_value(planned.clone()).unwrap();
    let plan = post.plan.as_mut().unwrap();
    plan.goes_out_at = Utc::now() + Duration::minutes(minutes);
    post.product.price_read_at = None;
    world.posts.save_post(&post).await.unwrap();
}

async fn read_week(world: &PostWorld, path: &str) -> Value {
    world.send((Method::GET, path), Value::Null).await.json
}

#[tokio::test]
async fn save_first_plan() {
    let world = PostWorld::build().await;
    let post = build_ready_post(&world, "").await;
    let plan = build_plan(&json!(["tiktok", "instagram", "tiktok"]));
    let planned = world.update_post(&post, ("plan", plan)).await.json;
    assert_eq!(planned["plan"]["places"], json!(["instagram", "tiktok"]));
    assert_eq!(planned["plan_time"]["time"], "18:00");
    assert_eq!(planned["plan_time"]["zone_name"], "New York");
    assert_eq!(planned["is_due"], json!(false));
    let week = read_week(&world, "/plan").await;
    assert_eq!(
        (week["due"].clone(), &week["is_first"]),
        (json!([]), &json!(true))
    );
    assert_eq!(week["days"][1]["planned"][0]["id"], post["id"]);
    assert_eq!(week["days"][1]["date"], planned["plan_time"]["date"]);
    let next = build_ready_post(&world, "").await;
    let plan = json!({ "places": ["facebook"], "time_zone": "Asia/Tokyo" });
    let planned = world.update_post(&next, ("plan", plan)).await.json;
    assert_eq!(planned["plan"]["time_zone"], ZONE);
    assert_eq!(planned["plan_time"]["date"], week["days"][2]["date"]);
    let path = format!("/posts/{}/plan", next["id"].as_str().unwrap());
    let call = (Method::DELETE, path.as_str());
    let deleted = world.send(call, Value::Null).await;
    assert_eq!(deleted.json["plan"], Value::Null);
}

#[tokio::test]
async fn reject_bad_plans() {
    let world = PostWorld::build().await;
    let post = build_ready_post(&world, "Take one bag for $99.").await;
    assert_eq!(post["claims"].as_array().unwrap().len(), 1);
    let plan = || build_plan(&json!(["instagram"]));
    let open = world.update_post(&post, ("plan", plan())).await;
    assert_eq!(open.status, StatusCode::BAD_REQUEST);
    let post = build_ready_post(&world, "").await;
    for body in [
        build_plan(&json!([])),
        json!({ "places": ["instagram"] }),
        json!({ "places": ["instagram"], "time_zone": "Moon/Base" }),
        json!({ "places": ["instagram"], "time_zone": ZONE,
            "time": { "kind": "at", "date": "2020-01-01", "time": "18:00" } }),
    ] {
        let bad = world.update_post(&post, ("plan", body.clone())).await;
        assert_eq!(bad.status, StatusCode::BAD_REQUEST, "{body}");
    }
    let path = format!("/posts/{}/calendar", post["id"].as_str().unwrap());
    let empty = world.send((Method::GET, path.as_str()), Value::Null).await;
    assert_eq!(empty.status, StatusCode::NOT_FOUND);
    let stranger = world
        .accounts
        .create_person_session("other@example.com")
        .await;
    let path = format!("/posts/{}/plan", post["id"].as_str().unwrap());
    let call = (Method::POST, path.as_str());
    let answer = world.accounts.send(call, Some(&stranger), plan()).await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn save_each_place() {
    let world = PostWorld::build().await;
    let post = build_ready_post(&world, "").await;
    let plan = build_plan(&json!(["instagram", "facebook"]));
    let planned = world.update_post(&post, ("plan", plan)).await.json;
    save_due(&world, &planned, -5).await;
    let week = read_week(&world, "/plan").await;
    assert_eq!(week["due"][0]["is_due"], json!(true));
    let place = json!({ "place": "instagram" });
    for _ in 0..2 {
        let first = world
            .update_post(&post, ("posted", place.clone()))
            .await
            .json;
        assert_eq!(first["plan"]["places"], json!(["facebook"]));
        assert_eq!(first["posted"].as_array().unwrap().len(), 1);
    }
    let hour = json!({ "time": { "kind": "hour" } });
    let later = world.update_post(&post, ("plan", hour)).await.json;
    assert_eq!(
        (&later["is_due"], &later["plan"]["places"]),
        (&json!(false), &json!(["facebook"]))
    );
    let place = json!({ "place": "facebook" });
    let last = world.update_post(&post, ("posted", place)).await.json;
    assert_eq!(last["plan"], Value::Null);
    let week = read_week(&world, "/plan").await;
    assert_eq!(week["days"][0]["posted"].as_array().unwrap().len(), 2);
    let old = read_week(&world, "/plan?week=-1").await;
    assert_ne!(old["days"][0]["date"], week["days"][0]["date"]);
}

#[tokio::test]
async fn update_zone_of_plans() {
    let world = PostWorld::build().await;
    let post = build_ready_post(&world, "").await;
    let plan = build_plan(&json!(["instagram"]));
    world.update_post(&post, ("plan", plan)).await;
    let body = json!({ "time_zone": "Europe/Berlin" });
    let saved = world.send((Method::PUT, "/plan/zone"), body).await;
    assert_eq!(saved.status, StatusCode::NO_CONTENT);
    let path = format!("/posts/{}", post["id"].as_str().unwrap());
    let moved = read_week(&world, &path).await;
    assert_eq!(moved["plan_time"]["time"], "18:00");
    assert_eq!(moved["plan_time"]["zone_name"], "Berlin");
    let bad = json!({ "time_zone": "Berlin" });
    let answer = world.send((Method::PUT, "/plan/zone"), bad).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
}
