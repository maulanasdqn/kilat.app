#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use chrono::{Duration, Utc};
use common::post_world::PostWorld;
use kilat_core::domain::post_port::PostRepository;
use serde_json::{json, Value};
use uuid::Uuid;

async fn read_page(world: &PostWorld, query: &str) -> Value {
    let path = format!("/results?{query}");
    let answer = world.send((Method::GET, &path), Value::Null).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
    answer.json
}

async fn find_owner(world: &PostWorld) -> Uuid {
    let (_, token) = world.cookie.split_once('=').unwrap();
    let service = &world.accounts.state.accounts.service;
    let found = service.find_session(token).await.unwrap();
    found.unwrap().tenant.id
}

async fn create_draft(world: &PostWorld, first_line: &str) -> Value {
    let post = world.create_post(json!({ "idea": "Fresh beans" })).await;
    let words = json!({ "first_line": first_line, "text": "Ours do.", "last_line": "" });
    let path = format!("/posts/{}/words", post["id"].as_str().unwrap());
    world.send((Method::PUT, &path), words).await.json
}

async fn create_out(world: &PostWorld, (place, days): (&str, i64)) -> Value {
    let post = create_draft(world, place).await;
    let plan = json!({ "places": [place], "time_zone": "UTC" });
    let planned = world.update_post(&post, ("plan", plan)).await;
    assert_eq!(planned.status, StatusCode::OK, "{}", planned.json);
    let body = json!({ "place": place });
    let posted = world.update_post(&post, ("posted", body)).await;
    assert_eq!(posted.status, StatusCode::OK, "{}", posted.json);
    let owner = find_owner(world).await;
    let id = Uuid::parse_str(post["id"].as_str().unwrap()).unwrap();
    let mut saved = world.posts.find_post(owner, id).await.unwrap().unwrap();
    saved.posted[0].posted_at = Utc::now() - Duration::days(days);
    world.posts.save_post(&saved).await.unwrap();
    post
}

fn build_path(row: &Value) -> String {
    let find = |key: &str| row[key].as_str().unwrap().to_string();
    format!("/results/{}/{}", find("post_id"), find("turn"))
}

#[tokio::test]
async fn save_numbers_by_hand() {
    let world = PostWorld::build().await;
    let empty = read_page(&world, "max=20").await;
    assert_eq!(
        (&empty["days"], &empty["has_posts"]),
        (&json!(30), &json!(false))
    );
    create_out(&world, ("tiktok", 0)).await;
    create_out(&world, ("instagram", 3)).await;
    create_out(&world, ("x", 40)).await;
    let page = read_page(&world, "max=20").await;
    assert_eq!(
        (&page["count"], &page["rows"][0]["is_today"]),
        (&json!(2), &json!(true))
    );
    let row = &page["rows"][1];
    assert_eq!(
        (&row["title"], &row["numbers"]),
        (&json!("instagram"), &Value::Null)
    );
    let path = build_path(row);
    let body = json!({ "views": 2300, "likes": 118 });
    let saved = world.send((Method::PUT, &path), body).await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.json);
    assert_eq!(saved.json["rate"], 5);
    assert_eq!(saved.json["numbers"]["comments"], Value::Null);
    let one = world.send((Method::GET, &path), Value::Null).await;
    assert_eq!(one.json["saved_time"]["day"], "today");
    let sorted = read_page(&world, "max=1&sort=views&days=7").await;
    assert_eq!(sorted["rows"][0]["title"], "instagram");
    assert_eq!(sorted["has_more"], true);
    let views = json!({ "count": 2300, "post_count": 1, "change": null });
    assert_eq!(sorted["sums"]["views"], views);
}

#[tokio::test]
async fn reject_numbers_of_others() {
    let world = PostWorld::build().await;
    create_out(&world, ("tiktok", 2)).await;
    let page = read_page(&world, "max=20").await;
    let path = build_path(&page["rows"][0]);
    let wrong = world
        .send((Method::PUT, &path), json!({ "views": -4 }))
        .await;
    assert_eq!(wrong.status, StatusCode::BAD_REQUEST);
    let other = world
        .accounts
        .create_person_session("other@example.com")
        .await;
    let call = (Method::PUT, path.as_str());
    let answer = world
        .accounts
        .send(call, Some(&other), json!({ "views": 4 }))
        .await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
    let missing = format!("{}-1", build_path(&page["rows"][0]));
    let answer = world.send((Method::GET, &missing), Value::Null).await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn find_asked_post_later() {
    let world = PostWorld::build().await;
    let read = || world.send((Method::GET, "/results/asked"), Value::Null);
    create_out(&world, ("tiktok", 0)).await;
    assert_eq!(read().await.json, Value::Null);
    create_out(&world, ("instagram", 2)).await;
    let asked = read().await.json;
    assert_eq!(asked["place"], "instagram");
    let saved = world
        .send((Method::PUT, &build_path(&asked)), json!({ "views": 9 }))
        .await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.json);
    assert_eq!(read().await.json, Value::Null);
}

#[tokio::test]
async fn show_next_post() {
    let world = PostWorld::build().await;
    let post = create_draft(&world, "Fresh beans").await;
    assert_eq!(read_page(&world, "max=20").await["next"], Value::Null);
    let time = json!({ "kind": "tomorrow" });
    let plan = json!({ "places": ["instagram"], "time_zone": "UTC", "time": time });
    let planned = world.update_post(&post, ("plan", plan)).await;
    assert_eq!(planned.status, StatusCode::OK, "{}", planned.json);
    let next = read_page(&world, "max=20").await["next"].clone();
    assert_eq!(
        (&next["post_id"], &next["time"]["day"]),
        (&post["id"], &json!("tomorrow"))
    );
    assert_eq!(next["is_due"], false);
    create_out(&world, ("x", 1)).await;
    assert_eq!(read_page(&world, "max=20").await["next"], Value::Null);
}

#[tokio::test]
async fn show_way_to_five() {
    let world = PostWorld::build().await;
    for (place, days) in [("instagram", 5), ("tiktok", 2), ("instagram", 4)] {
        create_out(&world, (place, days)).await;
    }
    let page = read_page(&world, "max=20").await;
    let last = build_path(&page["rows"][2]);
    let saved = world
        .send((Method::PUT, &last), json!({ "views": 9 }))
        .await;
    let way = saved.json["way"].clone();
    assert_eq!((&way["known"], &way["wanted"]), (&json!(1), &json!(5)));
    assert_eq!(build_path(&way["next"]), build_path(&page["rows"][1]));
    for place in [1, 0] {
        let path = build_path(&page["rows"][place]);
        let saved = world
            .send((Method::PUT, &path), json!({ "views": 9 }))
            .await;
        assert_eq!(saved.json["way"].is_null(), place == 0);
    }
    let one = world.send((Method::GET, &last), Value::Null).await;
    assert_eq!(one.json["numbers"]["views"], 9);
}

#[tokio::test]
async fn stop_question_of_post() {
    let world = PostWorld::build().await;
    for days in 1..=3 {
        create_out(&world, ("tiktok", days)).await;
    }
    let read = || world.send((Method::GET, "/results/asked"), Value::Null);
    let other = world.accounts.create_person_session("other@example.com");
    let other = other.await;
    for _ in 0..2 {
        let path = format!("{}/stop", build_path(&read().await.json));
        let call = (Method::POST, path.as_str());
        let answer = world.accounts.send(call, Some(&other), Value::Null).await;
        assert_eq!(answer.status, StatusCode::NOT_FOUND);
        let stopped = world.send((Method::POST, &path), Value::Null).await;
        assert_eq!(stopped.status, StatusCode::NO_CONTENT);
    }
    assert_eq!(read().await.json, Value::Null);
}
