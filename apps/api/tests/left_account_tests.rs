#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::account_world::{Answer, PASSWORD};
use common::credit_world::{CreditWorld, EMAIL, PLAN};
use serde_json::{json, Value};

const LEAVING: &str = "/account/leaving";
const LEFT: &str = "/account/left";
const RESTORE: &str = "/account/left/restore";
const SESSION: &str = "/account/session";

async fn build_paid() -> CreditWorld {
    let world = CreditWorld::build(1_000).await;
    let body = json!({ "plan": "starter" });
    let paid = world.posts.send((Method::POST, "/credits/checkout"), body);
    assert_eq!(paid.await.status, StatusCode::OK);
    world
}

async fn delete_account(world: &CreditWorld, password: &str) -> Answer {
    let body = json!({ "password": password });
    world.posts.send((Method::POST, LEAVING), body).await
}

async fn log_in(world: &CreditWorld) -> Answer {
    let body = json!({ "email": EMAIL, "password": PASSWORD });
    let accounts = &world.posts.accounts;
    accounts.send((Method::POST, SESSION), None, body).await
}

#[tokio::test]
async fn delete_with_password() {
    let world = build_paid().await;
    let page = world.load(LEAVING).await;
    assert_eq!((&page["brands"], &page["planned"]), (&json!(1), &json!(0)));
    assert!(page["plan"]["days_left"].as_i64().unwrap() > 12);
    assert_eq!(page["plan"]["is_ending"], false);
    let wrong = delete_account(&world, "wrong words").await;
    assert_eq!(wrong.status, StatusCode::BAD_REQUEST);
    assert_eq!(world.load("/account").await["email"], EMAIL);
    let done = delete_account(&world, PASSWORD).await;
    assert_eq!(done.status, StatusCode::NO_CONTENT, "{}", done.json);
    assert_eq!(done.cookie.as_deref(), Some("kilat_session="));
    let gone = world.posts.send((Method::GET, "/account"), Value::Null);
    assert_eq!(gone.await.status, StatusCode::UNAUTHORIZED);
    let mails = world.posts.accounts.mailer.list_mails();
    let last = mails.last().unwrap();
    let subject = "You deleted your kilat account";
    assert_eq!((&*last.to, &*last.subject), (EMAIL, subject));
    assert!(last.text.contains(page["last_day"].as_str().unwrap()));
}

#[tokio::test]
async fn restore_without_plan() {
    let world = build_paid().await;
    let done = delete_account(&world, PASSWORD).await;
    assert_eq!(done.status, StatusCode::NO_CONTENT, "{}", done.json);
    let opened = log_in(&world).await;
    assert_eq!(opened.status, StatusCode::OK, "{}", opened.json);
    let cookie = opened.cookie.as_deref();
    let load = |method: Method, path: &'static str| {
        let accounts = &world.posts.accounts;
        accounts.send((method, path), cookie, Value::Null)
    };
    let left = load(Method::GET, LEFT).await;
    assert_eq!(left.json["last_day"], opened.json["left_until"]);
    assert_eq!(left.json["brands"], 1, "{}", left.json);
    let back = load(Method::POST, RESTORE).await;
    assert_eq!(back.status, StatusCode::OK, "{}", back.json);
    assert_eq!(back.json["left_until"], Value::Null);
    let plan = load(Method::GET, PLAN).await;
    let status = &plan.json["subscription"]["status"];
    assert_ne!(status, "active", "{}", plan.json);
    let left = load(Method::GET, LEFT).await;
    assert_eq!(left.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn stop_delete_without_answer() {
    let world = build_paid().await;
    *world.payments.is_silent.lock().unwrap() = true;
    let refused = delete_account(&world, PASSWORD).await;
    assert_eq!(refused.status, StatusCode::BAD_GATEWAY);
    assert_eq!(world.load("/account").await["left_until"], Value::Null);
    let opened = log_in(&world).await;
    assert_eq!(opened.json["left_until"], Value::Null);
    let restored = world.posts.send((Method::POST, RESTORE), Value::Null);
    assert_eq!(restored.await.status, StatusCode::UNAUTHORIZED);
}
