#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::credit_world::{CreditWorld, PLAN};
use kilat_core::domain::credit::PlanKind;
use kilat_core::domain::plan_end::EndReason;
use serde_json::{json, Value};

const FOLLOWED: &str = "/brands/followed";

async fn save_follow(world: &CreditWorld, brand: &str) -> (StatusCode, Value) {
    let body = json!({ "brand": brand });
    let answer = world.posts.send((Method::POST, FOLLOWED), body).await;
    (answer.status, answer.json)
}

async fn read_status(world: &CreditWorld, path: &str) -> StatusCode {
    let call = (Method::GET, path);
    world.posts.send(call, Value::Null).await.status
}

async fn start_ended_trial(has_ads_after: bool) -> CreditWorld {
    let world = CreditWorld::build_with(500, has_ads_after).await;
    world.load(PLAN).await;
    world.end_period();
    world
}

#[tokio::test]
async fn show_trial_end_once() {
    let world = CreditWorld::build(500).await;
    assert_eq!(world.load("/account").await["plan_end"], Value::Null);
    world.end_period();
    assert_eq!(world.load("/account").await["plan_end"], "new");
    let seen = (Method::POST, "/credits/trial-end");
    let answer = world.posts.send(seen, Value::Null).await;
    assert_eq!(answer.status, StatusCode::NO_CONTENT);
    assert_eq!(world.load("/account").await["plan_end"], "seen");
}

#[tokio::test]
async fn read_work_after_trial() {
    let world = start_ended_trial(true).await;
    let work = world.load("/credits/work").await;
    assert_eq!((&work["posts"], &work["news"]), (&json!(0), &Value::Null));
    assert_eq!(work["has_open_ads"], true);
    assert_eq!(read_status(&world, "/ads").await, StatusCode::OK);
}

#[tokio::test]
async fn close_ads_after_trial() {
    let world = CreditWorld::build_with(500, false).await;
    world.load(PLAN).await;
    assert_eq!(read_status(&world, "/ads").await, StatusCode::OK);
    world.end_period();
    for path in ["/ads", "/products", "/advertisers", "/brand/ads"] {
        let status = read_status(&world, path).await;
        assert_eq!(status, StatusCode::PAYMENT_REQUIRED, "{path}");
    }
    let reasons = format!("/ads/{}/reasons", world.posts.accounts.ad.id);
    let status = read_status(&world, &reasons).await;
    assert_eq!(status, StatusCode::PAYMENT_REQUIRED);
    for path in ["/posts", "/folders", FOLLOWED, "/bookmarks"] {
        assert_eq!(read_status(&world, path).await, StatusCode::OK, "{path}");
    }
    let week = world.load("/brand/week").await;
    assert_eq!(week["has_open_ads"], false);
    let body = json!({ "plan": "starter" });
    let paid = world.posts.send((Method::POST, "/credits/checkout"), body);
    assert_eq!(paid.await.status, StatusCode::OK);
    assert_eq!(read_status(&world, "/ads").await, StatusCode::OK);
}

#[tokio::test]
async fn stop_at_plan_limit() {
    let world = CreditWorld::build(500).await;
    for index in 0..5 {
        let (status, body) = save_follow(&world, &format!("Brand {index}")).await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    }
    let (status, body) = save_follow(&world, "Brand 5").await;
    assert_eq!(status, StatusCode::PAYMENT_REQUIRED);
    let text = body["error"].as_str().unwrap();
    assert!(text.starts_with("In the free trial, you can follow 5"));
    let pro = json!({ "plan": "pro" });
    let paid = world.posts.send((Method::POST, "/credits/checkout"), pro);
    assert_eq!(paid.await.status, StatusCode::OK);
    let (status, _) = save_follow(&world, "Brand 5").await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn save_reason_for_end() {
    let world = CreditWorld::build(500).await;
    let plan = json!({ "plan": "pro" });
    let paid = world
        .posts
        .send((Method::POST, "/credits/checkout"), plan)
        .await;
    assert_eq!(paid.status, StatusCode::OK);
    let offers = world.load("/credits/offers").await;
    assert_eq!(offers["competitors"], 0);
    let end = json!({ "is_ending": true, "reason": "high_price" });
    let ended = world
        .posts
        .send((Method::PUT, "/credits/ending"), end)
        .await;
    assert_eq!(ended.status, StatusCode::NO_CONTENT);
    let (_, token) = world.posts.cookie.split_once('=').unwrap();
    let service = &world.posts.accounts.state.accounts.service;
    let session = service.find_session(token).await.unwrap().unwrap();
    let rows = world
        .billing
        .subscriptions
        .list_plan_ends(session.tenant.id);
    let rows = rows.await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].reason, EndReason::HighPrice);
    assert_eq!(rows[0].plan, PlanKind::Pro);
}
