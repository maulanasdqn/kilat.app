#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::account_world::{AccountWorld, PASSWORD};
use serde_json::{json, Value};

const EMAIL: &str = "sam@example.com";
const PATH: &str = "/account/devices";

async fn log_in(world: &AccountWorld) -> String {
    let body = json!({ "email": EMAIL, "password": PASSWORD });
    let call = (Method::POST, "/account/session");
    world.send(call, None, body).await.cookie.unwrap()
}

async fn send(world: &AccountWorld, call: (Method, &str), cookie: &str) -> Vec<Value> {
    let answer = world.send(call, Some(cookie), Value::Null).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
    answer.json.as_array().unwrap().clone()
}

async fn can_open(world: &AccountWorld, cookie: &str) -> bool {
    let call = (Method::GET, "/account");
    let answer = world.send(call, Some(cookie), Value::Null).await;
    answer.status == StatusCode::OK
}

#[tokio::test]
async fn log_out_other_devices() {
    let world = AccountWorld::build().await;
    let first = world.create_person_session(EMAIL).await;
    let other = world.create_person_session("tess@example.com").await;
    let (second, third) = (log_in(&world).await, log_in(&world).await);
    let rows = send(&world, (Method::GET, PATH), &second).await;
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0]["is_this"], true);
    assert_eq!(rows[0]["name"], "Windows, Chrome");
    assert_eq!(rows[1]["is_this"], false);
    let strange = send(&world, (Method::GET, PATH), &other).await;
    let path = format!("{PATH}/{}", strange[0]["id"].as_str().unwrap());
    let left = send(&world, (Method::DELETE, &path), &second).await;
    assert_eq!(left.len(), 3);
    assert!(can_open(&world, &other).await);
    let path = format!("{PATH}/{}", rows[1]["id"].as_str().unwrap());
    assert_eq!(
        send(&world, (Method::DELETE, &path), &second).await.len(),
        2
    );
    let own = send(&world, (Method::DELETE, PATH), &second).await;
    assert_eq!(own.len(), 1);
    assert!(can_open(&world, &second).await && can_open(&world, &other).await);
    assert!(!can_open(&world, &first).await && !can_open(&world, &third).await);
    let visitor = world.send((Method::GET, PATH), None, Value::Null).await;
    assert_eq!(visitor.status, StatusCode::UNAUTHORIZED);
}
