#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use chrono::{Duration, Utc};
use common::account_world::{AccountWorld, Answer, PASSWORD};
use kilat_core::infrastructure::login_code::build_code_at;
use serde_json::{json, Value};

const EMAIL: &str = "sam+shop@example.com";
const STEP: &str = "/account/step";

async fn log_in(world: &AccountWorld, code: Option<&str>) -> Answer {
    let body = json!({ "email": EMAIL, "password": PASSWORD, "code": code });
    let call = (Method::POST, "/account/session");
    world.send(call, None, body).await
}

async fn send(world: &AccountWorld, call: (Method, &str, &str), body: Value) -> Answer {
    let (method, path, cookie) = call;
    world.send((method, path), Some(cookie), body).await
}

fn build_near_code(key: &str, seconds: i64) -> String {
    build_code_at(key, Utc::now() + Duration::seconds(seconds)).unwrap()
}

async fn load_key(world: &AccountWorld, cookie: &str) -> Value {
    let call = (Method::POST, "/account/step/key", cookie);
    let built = send(world, call, json!({ "password": PASSWORD })).await;
    assert_eq!(built.status, StatusCode::OK, "{}", built.json);
    built.json
}

async fn use_first_code(world: &AccountWorld, cookie: &str) -> (Value, String, Answer) {
    let built = load_key(world, cookie).await;
    let code = build_near_code(built["key"].as_str().unwrap(), 0);
    let body = json!({ "code": code });
    let on = send(world, (Method::PUT, STEP, cookie), body).await;
    assert_eq!(on.status, StatusCode::OK, "{}", on.json);
    (built["key"].clone(), code, on)
}

async fn start_step(world: &AccountWorld, cookie: &str) -> (String, Vec<String>) {
    let (key, _, on) = use_first_code(world, cookie).await;
    let key = key.as_str().unwrap().to_string();
    let codes = serde_json::from_value(on.json["codes"].clone()).unwrap();
    (key, codes)
}

#[tokio::test]
async fn accept_app_code() {
    let world = AccountWorld::build().await;
    let cookie = world.create_person_session(EMAIL).await;
    assert_eq!(log_in(&world, None).await.status, StatusCode::OK);
    let (key, code, _) = use_first_code(&world, &cookie).await;
    let missing = log_in(&world, None).await;
    assert_eq!(missing.status, StatusCode::PRECONDITION_REQUIRED);
    assert_eq!(missing.cookie, None);
    let used = log_in(&world, Some(&code)).await;
    assert_eq!(used.status, StatusCode::BAD_REQUEST);
    let next = build_near_code(key.as_str().unwrap(), 30);
    let spaced = format!(" {} {} ", &next[..3], &next[3..]);
    let opened = log_in(&world, Some(&spaced)).await;
    assert_eq!(opened.status, StatusCode::OK, "{}", opened.json);
    assert!(opened.cookie.is_some());
    let again = log_in(&world, Some(&next)).await;
    assert_eq!(again.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn accept_spare_code() {
    let world = AccountWorld::build().await;
    let cookie = world.create_person_session(EMAIL).await;
    let (_, codes) = start_step(&world, &cookie).await;
    assert_eq!(codes.len(), 8);
    let typed = codes[0].to_uppercase().replace('-', " ");
    assert_eq!(log_in(&world, Some(&typed)).await.status, StatusCode::OK);
    let again = log_in(&world, Some(&codes[0])).await;
    assert_eq!(again.status, StatusCode::BAD_REQUEST);
    let step = send(&world, (Method::GET, STEP, &cookie), Value::Null).await;
    assert_eq!(step.json["spare_codes"], 7);
    assert!(step.json["started_at"].is_string());
    let call = (Method::POST, "/account/step/codes", cookie.as_str());
    let missing = send(&world, call.clone(), json!({ "password": PASSWORD })).await;
    assert_eq!(missing.status, StatusCode::PRECONDITION_REQUIRED);
    let fresh = send(&world, call, json!({ "code": codes[2] })).await;
    let first = fresh.json["codes"][0].as_str().unwrap();
    let old = log_in(&world, Some(&codes[1])).await;
    assert_eq!(old.status, StatusCode::BAD_REQUEST);
    assert_eq!(log_in(&world, Some(first)).await.status, StatusCode::OK);
}

#[tokio::test]
async fn hide_step_from_visitor() {
    let world = AccountWorld::build().await;
    let cookie = world.create_person_session(EMAIL).await;
    start_step(&world, &cookie).await;
    let body = json!({ "email": EMAIL, "password": "not the password" });
    let call = (Method::POST, "/account/session");
    let wrong = world.send(call, None, body).await;
    assert_eq!(wrong.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn stop_after_wrong_codes() {
    let world = AccountWorld::build().await;
    let cookie = world.create_person_session(EMAIL).await;
    let (_, codes) = start_step(&world, &cookie).await;
    for _ in 0..5 {
        let wrong = log_in(&world, Some("abcd-abcd")).await;
        assert_eq!(wrong.status, StatusCode::BAD_REQUEST);
    }
    let stopped = log_in(&world, Some(&codes[0])).await;
    assert_eq!(stopped.status, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn start_and_stop_step() {
    let world = AccountWorld::build().await;
    let cookie = world.create_person_session(EMAIL).await;
    let call = (Method::POST, "/account/step/key", cookie.as_str());
    let wrong = send(&world, call, json!({ "password": "not the password" })).await;
    assert_eq!(wrong.status, StatusCode::BAD_REQUEST);
    let built = load_key(&world, &cookie).await;
    let address = built["address"].as_str().unwrap();
    assert!(address.starts_with("otpauth://totp/kilat:sam%2Bshop%40example.com?secret="));
    let bad = send(
        &world,
        (Method::PUT, STEP, &cookie),
        json!({ "code": "12" }),
    )
    .await;
    assert_eq!(bad.status, StatusCode::BAD_REQUEST);
    assert_eq!(log_in(&world, None).await.status, StatusCode::OK);
    let (_, codes) = start_step(&world, &cookie).await;
    let call = (Method::POST, "/account/step/off", cookie.as_str());
    let off = send(&world, call, json!({ "code": codes[0] })).await;
    assert_eq!(off.status, StatusCode::NO_CONTENT, "{}", off.json);
    assert_eq!(log_in(&world, None).await.status, StatusCode::OK);
    let mails = world.mailer.list_mails();
    let last = mails.iter().rev().take(2).map(|mail| mail.subject.as_str());
    let last: Vec<_> = last.collect();
    let wanted = [
        "The second step to log in is off",
        "The second step to log in is on",
    ];
    assert_eq!(last, wanted);
}

#[tokio::test]
async fn move_step_to_phone() {
    let world = AccountWorld::build().await;
    let cookie = world.create_person_session(EMAIL).await;
    let (old, codes) = start_step(&world, &cookie).await;
    let call = (Method::POST, "/account/step/key", cookie.as_str());
    let built = send(&world, call, json!({ "code": codes[0] })).await;
    let key = built.json["key"].as_str().unwrap();
    let opened = log_in(&world, Some(&build_near_code(&old, 30))).await;
    assert_eq!(
        opened.status,
        StatusCode::OK,
        "The old phone stopped too early."
    );
    let body = json!({ "code": build_near_code(key, 0) });
    let moved = send(&world, (Method::PUT, STEP, &cookie), body).await;
    assert_eq!(moved.json, json!({ "codes": [] }));
    let late = log_in(&world, Some(&build_near_code(&old, 0))).await;
    assert_eq!(late.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn show_same_key_again() {
    let world = AccountWorld::build().await;
    let cookie = world.create_person_session(EMAIL).await;
    let empty = send(&world, (Method::GET, STEP, &cookie), Value::Null).await;
    assert_eq!(empty.json["has_key"], false);
    let first = load_key(&world, &cookie).await;
    let again = load_key(&world, &cookie).await;
    assert_eq!(first["key"], again["key"]);
    assert_eq!(again["has_old_key"], false);
    let step = send(&world, (Method::GET, STEP, &cookie), Value::Null).await;
    assert_eq!(step.json["has_key"], true);
    assert!(step.json["started_at"].is_null());
    start_step(&world, &cookie).await;
    let step = send(&world, (Method::GET, STEP, &cookie), Value::Null).await;
    assert_eq!(step.json["has_key"], false);
}
