#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use chrono::{Duration, Utc};
use common::credit_world::{CreditWorld, PLAN};
use common::post_world::PostWorld;
use kilat_api::http::marketing::video_news::send_video_mails;
use kilat_core::domain::media::MediaObject;
use kilat_core::domain::source_search::format_month;
use serde_json::{json, Value};

const KEY: &str = "videos/a.mp4";

async fn build_post(world: &PostWorld, first_line: &str) -> String {
    let post = world.create_post(json!({ "idea": "Fresh beans" })).await;
    let id = post["id"].as_str().unwrap().to_string();
    let words = json!({ "first_line": first_line, "text": "Ours do.", "last_line": "" });
    let path = format!("/posts/{id}/words");
    let answer = world.send((Method::PUT, &path), words).await;
    assert_eq!(answer.json["claims"], json!([]), "{}", answer.json);
    id
}

async fn send(world: &PostWorld, method: Method, path: &str) -> (StatusCode, Value) {
    let answer = world.send((method, path), Value::Null).await;
    (answer.status, answer.json)
}

async fn start_file(world: &PostWorld, id: &str) -> (StatusCode, Value) {
    send(world, Method::POST, &format!("/posts/{id}/video/file")).await
}

async fn save_file(world: &PostWorld, result: Result<String, String>) {
    let marketing = &world.accounts.state.marketing;
    let object = MediaObject {
        bytes: vec![7; 10],
        content_type: "video/mp4".into(),
    };
    marketing.media.save_object(KEY, &object).await.unwrap();
    let files = &marketing.post_videos.files;
    let owned = files.claim_file(Utc::now()).await.unwrap().unwrap();
    let end = owned.file.build_end(result);
    assert!(files.save_file_end(owned.post_id, &end).await.unwrap());
}

#[tokio::test]
async fn create_video_file() {
    let world = PostWorld::build().await;
    let id = build_post(&world, "Fresh beans").await;
    let path = format!("/posts/{id}/video/file");
    let (status, _) = send(&world, Method::GET, &path).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, video) = start_file(&world, &id).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{video}");
    assert_eq!(video["file"]["state"], "waiting");
    assert_eq!(video["file"]["seconds_left"], 60);
    let (_, again) = start_file(&world, &id).await;
    assert_eq!(again["file"]["id"], video["file"]["id"]);
    save_file(&world, Ok(KEY.into())).await;
    let (_, state) = send(&world, Method::GET, &format!("/posts/{id}/video/state")).await;
    assert_eq!(state["has_file"], true, "{state}");
    let (_, video) = send(&world, Method::GET, &format!("/posts/{id}/video")).await;
    assert_eq!(video["file"]["state"], "ready");
    assert_eq!(video["file"]["is_current"], true);
    assert_eq!(send(&world, Method::GET, &path).await.0, StatusCode::OK);
    let (_, same) = start_file(&world, &id).await;
    assert_eq!(same["file"]["id"], video["file"]["id"]);
}

#[tokio::test]
async fn stop_after_daily_limit() {
    let world = PostWorld::build().await;
    for count in 0..3 {
        let id = build_post(&world, &format!("Fresh beans {}", ["a", "b", "c"][count])).await;
        let (status, answer) = start_file(&world, &id).await;
        let is_open = count < 2;
        let wanted = if is_open { 202 } else { 402 };
        assert_eq!(status.as_u16(), wanted, "{answer}");
    }
}

#[tokio::test]
async fn stop_after_monthly_limit() {
    let world = CreditWorld::build(500).await;
    world.accept_email().await;
    let id = build_post(&world.posts, "Fresh beans").await;
    let slots = &world.posts.accounts.state.marketing.brand_state.searches;
    let owner = world.find_workspace();
    let key = format!("video-files:{owner}:{}", format_month(Utc::now()));
    for _ in 0..3 {
        assert!(slots.try_take_slot(&key, 3).await.unwrap());
    }
    let (status, answer) = start_file(&world.posts, &id).await;
    assert_eq!(status, StatusCode::PAYMENT_REQUIRED, "{answer}");
    assert!(answer.to_string().contains("this month"), "{answer}");
}

#[tokio::test]
async fn stop_file_with_claim() {
    let world = PostWorld::build().await;
    let id = build_post(&world, "Fresh beans").await;
    let path = format!("/posts/{id}/video");
    let (_, video) = send(&world, Method::GET, &path).await;
    let mut scenes = video["scenes"].clone();
    scenes[0]["words"] = json!("We sold 900 bags last week");
    let body = json!({ "scenes": scenes, "known_at": video["updated_at"] });
    let saved = world.send((Method::PUT, &path), body.clone()).await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.json);
    let (status, answer) = start_file(&world, &id).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(answer["file"], Value::Null);
    assert_eq!(answer["claims"].as_array().unwrap().len(), 1);
    let same = world.send((Method::PUT, &path), body.clone()).await;
    assert_eq!(same.status, StatusCode::OK);
    let mut other = body;
    other["scenes"][0]["words"] = json!("Our beans");
    let late = world.send((Method::PUT, &path), other).await;
    assert_eq!(late.status, StatusCode::CONFLICT, "{}", late.json);
}

#[tokio::test]
async fn stop_file_after_plan() {
    let world = CreditWorld::build(500).await;
    world.accept_email().await;
    let id = build_post(&world.posts, "Fresh beans").await;
    world.load(PLAN).await;
    world.end_period();
    let (status, answer) = start_file(&world.posts, &id).await;
    assert_eq!(status, StatusCode::PAYMENT_REQUIRED, "{answer}");
    let path = format!("/posts/{id}/video");
    let (status, video) = send(&world.posts, Method::GET, &path).await;
    assert_eq!((status, &video["file"]), (StatusCode::OK, &Value::Null));
}

#[tokio::test]
async fn send_mail_of_file() {
    let world = PostWorld::build().await;
    let accounts = &world.accounts;
    accounts
        .accept_email_link("first@example.com", &world.cookie)
        .await;
    let ends = [Ok(KEY.to_string()), Err("No".to_string())];
    let wanted = ["is ready", "did not work"];
    for (end, words) in ends.into_iter().zip(wanted) {
        let id = build_post(&world, "Fresh beans").await;
        start_file(&world, &id).await;
        let (_, news) = send(&world, Method::GET, "/posts/videos").await;
        assert_eq!(news[0]["post_id"], id, "{news}");
        save_file(&world, end).await;
        let count = accounts.mailer.list_mails().len();
        for later in [1, 60, 90] {
            let now = Utc::now() + Duration::seconds(later);
            send_video_mails(&accounts.state, now).await.unwrap();
        }
        let mails = accounts.mailer.list_mails().split_off(count);
        assert_eq!(mails.len(), 1);
        assert!(mails[0].subject.ends_with(words), "{}", mails[0].subject);
        assert!(mails[0].text.contains(&format!("{id}/video/file")));
        let path = format!("/posts/{id}/video/seen");
        let (status, _) = send(&world, Method::POST, &path).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let (_, news) = send(&world, Method::GET, "/posts/videos").await;
        assert_eq!(news, json!([]));
    }
}
