#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use std::sync::Arc;

use axum::http::{Method, StatusCode};
use chrono::Utc;
use kilat_api::http::launch::send_launch_mails;
use kilat_api::http::AppState;
use serde_json::{json, Value};

use common::account_world::{AccountWorld, Answer};

async fn build_closed_world() -> AccountWorld {
    let mut world = AccountWorld::build().await;
    open_sign_up(&mut world, false);
    world
}

fn open_sign_up(world: &mut AccountWorld, is_open: bool) {
    let state: &mut AppState = Arc::get_mut(&mut world.state).unwrap();
    state.accounts.is_sign_up_open = is_open;
}

async fn send_email(world: &AccountWorld, body: Value) -> Answer {
    let call = (Method::POST, "/launch/visitors");
    world.send(call, None, body).await
}

#[tokio::test]
async fn save_email_and_change() {
    let world = build_closed_world().await;
    let first = send_email(&world, json!({ "email": "ana@exmaple.com" })).await;
    assert_eq!(first.status, StatusCode::OK);
    let body = json!({ "email": " Ana@Example.com", "key": first.json["key"], "source": "Google" });
    let second = send_email(&world, body).await;
    assert_eq!(second.json["key"], first.json["key"]);
    let again = send_email(&world, json!({ "email": "ana@example.com" })).await;
    assert_eq!(again.status, StatusCode::OK);
    assert!(again.json["key"].is_string());
    assert_ne!(again.json["key"], first.json["key"]);
    let launches = &world.state.accounts.launches;
    let sources = launches.list_launch_sources().await.unwrap();
    assert_eq!(json!(sources), json!([{ "source": "google", "count": 1 }]));
}

#[tokio::test]
async fn reject_wrong_visits() {
    let mut world = build_closed_world().await;
    let answer = send_email(&world, json!({ "email": "ana" })).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    for turn in 0..11 {
        let answer = send_email(&world, json!({ "email": format!("a{turn}@example.com") })).await;
        let wanted = if turn < 10 { 200 } else { 429 };
        assert_eq!(answer.status.as_u16(), wanted, "{turn}");
    }
    open_sign_up(&mut world, true);
    let answer = send_email(&world, json!({ "email": "bea@example.com" })).await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
    let call = (Method::GET, "/admin/launch/sources");
    let answer = world.send(call, None, json!(null)).await;
    assert_eq!(answer.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn send_one_launch_mail() {
    let mut world = build_closed_world().await;
    for email in ["ana@example.com", "bea@example.com"] {
        send_email(&world, json!({ "email": email })).await;
    }
    send_launch_mails(&world.state, Utc::now()).await.unwrap();
    assert!(world.mailer.list_mails().is_empty());
    open_sign_up(&mut world, true);
    for _ in 0..2 {
        send_launch_mails(&world.state, Utc::now()).await.unwrap();
    }
    let mails = world.mailer.list_mails();
    let people: Vec<&str> = mails.iter().map(|mail| mail.to.as_str()).collect();
    assert_eq!(people, ["ana@example.com", "bea@example.com"]);
    assert!(mails[0].text.contains("https://kilat.test/sign-up"));
    let launches = &world.state.accounts.launches;
    assert!(launches.list_launch_sources().await.unwrap().is_empty());
}
