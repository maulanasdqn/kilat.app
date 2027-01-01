#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::account_world::AccountWorld;
use common::discord_world::{build_call, build_signature, save_message, send_signed};
use serde_json::{json, Value};

const EMAIL: &str = "first@example.com";
const PROJECT: &str = "6f1a1d0e-5a50-4a55-9c5c-0d4f6f0f0a11";

async fn send_path(world: &AccountWorld, call: (Method, &str), cookie: &str) -> Value {
    let answer = world.send(call, Some(cookie), Value::Null).await;
    assert!(answer.status.is_success(), "{}", answer.json);
    answer.json
}

async fn read_start_key(world: &AccountWorld, cookie: &str) -> String {
    let call = (Method::POST, "/discord/start");
    let body = json!({ "project_id": PROJECT });
    let start = world.send(call, Some(cookie), body).await.json;
    let page = start["page"].as_str().unwrap();
    page.split_once("state=").unwrap().1.to_string()
}

async fn send_code(world: &AccountWorld, cookie: &str, (key, code): (&str, &str)) -> StatusCode {
    let body = json!({ "key": key, "code": code });
    let call = (Method::POST, "/discord/finish");
    let answer = world.send(call, Some(cookie), body).await;
    if answer.status == StatusCode::OK {
        assert_eq!(answer.json["project_id"], PROJECT);
    }
    answer.status
}

async fn connect_person(world: &AccountWorld, email: &str) -> String {
    let cookie = world.create_person_session(email).await;
    let key = read_start_key(world, &cookie).await;
    let status = send_code(world, &cookie, (&key, "user-44")).await;
    assert_eq!(status, StatusCode::OK);
    cookie
}

async fn load_view(world: &AccountWorld, cookie: &str) -> Value {
    send_path(world, (Method::GET, "/discord"), cookie).await
}

#[tokio::test]
async fn accept_signed_calls() {
    let world = AccountWorld::build().await;
    let ping = json!({ "type": 1 }).to_string();
    let good = build_signature(&ping);
    let (status, answer) = send_signed(&world, &ping, &good).await;
    assert_eq!((status, answer), (StatusCode::OK, json!({ "type": 1 })));
    for bad in ["", "zz", &build_signature("{}")] {
        let (status, _) = send_signed(&world, &ping, bad).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }
}

#[tokio::test]
async fn save_message_for_person() {
    let world = AccountWorld::build().await;
    let call = build_call("33", "Who sends fresh beans to Texas?");
    let unknown = save_message(&world, &call).await;
    assert!(unknown.contains("connect Discord"));
    let cookie = connect_person(&world, EMAIL).await;
    assert_eq!(save_message(&world, &call).await, "Saved in kilat");
    let again = save_message(&world, &call).await;
    assert_eq!(again, "This message is in kilat already");
    let second = build_call("34", "Any decaf?");
    assert_eq!(save_message(&world, &second).await, "Saved in kilat");
    let view = load_view(&world, &cookie).await;
    assert_eq!(
        (&view["is_connected"], &view["kept_days"]),
        (&json!(true), &json!(30))
    );
    let requests = view["requests"].as_array().unwrap();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[0]["text"], "Any decaf?");
    assert!(requests[0]["minutes_ago"].is_i64());
    assert_eq!(requests[1]["link"], "https://discord.com/channels/11/22/33");
    let all = view.to_string();
    assert!(!["maya.brews", "\"66\"", "abc"]
        .iter()
        .any(|part| all.contains(part)));
}

#[tokio::test]
async fn stop_message_without_words() {
    let world = AccountWorld::build().await;
    let cookie = connect_person(&world, EMAIL).await;
    let empty = save_message(&world, &build_call("33", " ")).await;
    assert!(empty.contains("only messages with words"));
    let mut private = build_call("33", "Hello");
    private["guild_id"] = Value::Null;
    assert!(save_message(&world, &private)
        .await
        .contains("from a server"));
    assert_eq!(load_view(&world, &cookie).await["requests"], json!([]));
}

#[tokio::test]
async fn update_only_own_request() {
    let world = AccountWorld::build().await;
    let cookie = connect_person(&world, EMAIL).await;
    let other = world.create_person_session("second@example.com").await;
    save_message(&world, &build_call("33", "Any decaf?")).await;
    let view = load_view(&world, &cookie).await;
    let id = view["requests"][0]["id"].as_str().unwrap().to_string();
    let (answered, removed) = (
        format!("/discord/requests/{id}/answered"),
        format!("/discord/requests/{id}/removed"),
    );
    send_path(&world, (Method::POST, &answered), &other).await;
    send_path(&world, (Method::POST, &removed), &other).await;
    let view = load_view(&world, &cookie).await;
    assert_eq!(view["requests"][0]["answered_at"], Value::Null);
    send_path(&world, (Method::POST, &answered), &cookie).await;
    send_path(&world, (Method::POST, &removed), &cookie).await;
    assert_eq!(load_view(&world, &cookie).await["requests"], json!([]));
    send_path(&world, (Method::DELETE, &removed), &cookie).await;
    let view = load_view(&world, &cookie).await;
    assert!(view["requests"][0]["answered_at"].is_string());
    assert_eq!(load_view(&world, &other).await["requests"], json!([]));
}

#[tokio::test]
async fn stop_start_for_others() {
    let world = AccountWorld::build().await;
    let first = world.create_person_session(EMAIL).await;
    let second = world.create_person_session("second@example.com").await;
    let key = read_start_key(&world, &first).await;
    let status = send_code(&world, &second, (&key, "user-44")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let status = send_code(&world, &first, (&key, "user-44")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let key = read_start_key(&world, &first).await;
    let status = send_code(&world, &first, (&key, "bad")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(load_view(&world, &first).await["is_connected"], false);
}

#[tokio::test]
async fn delete_all_with_connection() {
    let world = AccountWorld::build().await;
    let cookie = connect_person(&world, EMAIL).await;
    let call = build_call("33", "Any decaf?");
    save_message(&world, &call).await;
    send_path(&world, (Method::DELETE, "/discord"), &cookie).await;
    let view = load_view(&world, &cookie).await;
    assert_eq!(
        (&view["is_connected"], &view["requests"]),
        (&json!(false), &json!([]))
    );
    assert!(save_message(&world, &call)
        .await
        .contains("connect Discord"));
}

#[tokio::test]
async fn delete_after_account_leaves() {
    let world = AccountWorld::build().await;
    let cookie = connect_person(&world, EMAIL).await;
    let call = build_call("33", "Any decaf?");
    save_message(&world, &call).await;
    let body = json!({ "password": common::account_world::PASSWORD });
    let leave = (Method::POST, "/account/leaving");
    let answer = world.send(leave, Some(&cookie), body).await;
    assert_eq!(answer.status, StatusCode::NO_CONTENT);
    assert!(save_message(&world, &call)
        .await
        .contains("connect Discord"));
}

#[tokio::test]
async fn hide_list_from_visitors() {
    let world = AccountWorld::build().await;
    for path in ["/discord", "/discord/start"] {
        let method = if path == "/discord" {
            Method::GET
        } else {
            Method::POST
        };
        let body = json!({ "project_id": PROJECT });
        let answer = world.send((method, path), None, body).await;
        assert_eq!(answer.status, StatusCode::UNAUTHORIZED);
    }
}
