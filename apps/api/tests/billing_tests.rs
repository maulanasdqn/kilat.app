#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use chrono::{DateTime, Duration, Utc};
use common::credit_world::{CreditWorld, PLAN};
use serde_json::{json, Value};

const CHECKOUT: &str = "/credits/checkout";
const MOVE: &str = "/credits/move";
const ENDING: &str = "/credits/ending";

async fn send(world: &CreditWorld, call: (Method, &str), body: Value) -> (StatusCode, Value) {
    let answer = world.posts.send(call, body).await;
    (answer.status, answer.json)
}

async fn start_plan(world: &CreditWorld, plan: &str) -> (StatusCode, Value) {
    send(world, (Method::POST, CHECKOUT), json!({ "plan": plan })).await
}

fn read_day(row: &Value) -> DateTime<Utc> {
    row.as_str().unwrap().parse().unwrap()
}

#[tokio::test]
async fn start_plan_in_trial() {
    let world = CreditWorld::build(500).await;
    let offers = world.load("/credits/offers").await;
    assert_eq!(offers["advice"], "starter");
    assert_eq!(offers["offers"][1]["posts"], 67);
    let free_until = read_day(&offers["free_until"]);
    let (status, page) = start_plan(&world, "starter").await;
    assert_eq!(status, StatusCode::OK);
    let url = "https://kilat.test/settings/credits/done";
    assert_eq!(page["url"], url);
    let plan = world.load(PLAN).await;
    assert_eq!(
        (&plan["plan"], &plan["granted"]),
        (&json!("trial"), &json!(500))
    );
    let subscription = &plan["subscription"];
    assert_eq!(subscription["next_bill_cents"], 4_900);
    assert_eq!(read_day(&subscription["next_bill_at"]), free_until);
    let (status, again) = start_plan(&world, "pro").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{again}");
}

#[tokio::test]
async fn start_plan_after_trial() {
    let world = CreditWorld::build(500).await;
    world.load(PLAN).await;
    world.end_period();
    assert_eq!(start_plan(&world, "starter").await.0, StatusCode::OK);
    let plan = world.load(PLAN).await;
    assert_eq!(
        (&plan["plan"], &plan["is_over"]),
        (&json!("starter"), &json!(false))
    );
    assert_eq!(plan["credits_left"], 2_000);
    let invoices = world.load("/credits/invoices").await;
    assert_eq!(invoices[0]["cents"], 4_900);
}

#[tokio::test]
async fn move_to_bigger_plan() {
    let world = CreditWorld::build(500).await;
    world.load(PLAN).await;
    world.end_period();
    start_plan(&world, "starter").await;
    world
        .posts
        .create_post(json!({ "idea": "Fresh beans" }))
        .await;
    world.wait_for_credits(1_926).await;
    tokio::time::sleep(std::time::Duration::from_millis(1_100)).await;
    let mut wanted = world.load("/credits/move?plan=pro").await;
    assert_eq!(wanted["is_now"], true);
    let today = wanted["cents_today"].as_i64().unwrap();
    assert!((4_900..5_200).contains(&today), "{today}");
    let real = wanted["cents_today"].clone();
    wanted["cents_today"] = json!(1);
    let wrong = send(&world, (Method::POST, MOVE), wanted.clone()).await;
    assert_eq!(wrong.0, StatusCode::BAD_REQUEST);
    wanted["cents_today"] = real;
    *world.payments.is_card_refused.lock().unwrap() = true;
    let refused = send(&world, (Method::POST, MOVE), wanted.clone()).await;
    assert_eq!(refused.0, StatusCode::PAYMENT_REQUIRED);
    assert_eq!(world.load(PLAN).await["plan"], "starter");
    *world.payments.is_card_refused.lock().unwrap() = false;
    let moved = send(&world, (Method::POST, MOVE), wanted).await;
    assert_eq!(moved.0, StatusCode::NO_CONTENT, "{}", moved.1);
    let plan = world.load(PLAN).await;
    assert_eq!(
        (&plan["plan"], &plan["credits_left"]),
        (&json!("pro"), &json!(6_926))
    );
}

#[tokio::test]
async fn move_to_smaller_plan() {
    let world = CreditWorld::build(500).await;
    world.load(PLAN).await;
    world.end_period();
    start_plan(&world, "pro").await;
    let wanted = world.load("/credits/move?plan=starter").await;
    assert_eq!(
        (&wanted["cents_today"], &wanted["is_now"]),
        (&json!(0), &json!(false))
    );
    send(&world, (Method::POST, MOVE), wanted).await;
    let plan = world.load(PLAN).await;
    assert_eq!(
        (&plan["plan"], &plan["credits_left"]),
        (&json!("pro"), &json!(5_000))
    );
    assert_eq!(plan["subscription"]["plan"], "starter");
    let back = world.load("/credits/move?plan=pro").await;
    assert_eq!(back["cents_today"], 0);
}

#[tokio::test]
async fn stop_plan_and_return() {
    let world = CreditWorld::build(500).await;
    let ending = |is_ending| json!({ "is_ending": is_ending });
    let early = send(&world, (Method::PUT, ENDING), ending(true)).await;
    assert_eq!(early.0, StatusCode::BAD_REQUEST);
    start_plan(&world, "starter").await;
    let last = || {
        let periods = world.credits.periods.lock().unwrap();
        let period = periods.values().next().unwrap();
        period.open_until.unwrap() - period.ends_at
    };
    assert_eq!(last(), Duration::days(7));
    let ended = send(&world, (Method::PUT, ENDING), ending(true)).await;
    assert_eq!(ended.0, StatusCode::NO_CONTENT);
    assert_eq!(last(), Duration::zero());
    assert_eq!(world.load(PLAN).await["subscription"]["is_ending"], true);
    send(&world, (Method::PUT, ENDING), ending(false)).await;
    assert_eq!(last(), Duration::days(7));
}

#[tokio::test]
async fn start_plan_today() {
    let world = CreditWorld::build(500).await;
    let body = json!({ "plan": "starter", "is_today": true });
    let paid = send(&world, (Method::POST, CHECKOUT), body).await;
    assert_eq!(paid.0, StatusCode::OK, "{}", paid.1);
    let plan = world.load(PLAN).await;
    assert_eq!(
        (&plan["plan"], &plan["credits_left"]),
        (&json!("starter"), &json!(2_000))
    );
}

#[tokio::test]
async fn stop_trial_and_pay() {
    let world = CreditWorld::build(500).await;
    start_plan(&world, "starter").await;
    let later = world.load("/credits/move?plan=pro").await;
    assert_eq!(
        (&later["cents_today"], &later["is_now"]),
        (&json!(0), &json!(false))
    );
    let wanted = world.load("/credits/move?plan=pro&is_today=true").await;
    assert_eq!(
        (&wanted["cents_today"], &wanted["is_now"]),
        (&json!(9_900), &json!(true))
    );
    let moved = send(&world, (Method::POST, MOVE), wanted).await;
    assert_eq!(moved.0, StatusCode::NO_CONTENT, "{}", moved.1);
    let plan = world.load(PLAN).await;
    assert_eq!(
        (&plan["plan"], &plan["credits_left"]),
        (&json!("pro"), &json!(5_000))
    );
    assert_eq!(plan["subscription"]["is_in_trial"], false);
}

#[tokio::test]
async fn show_day_of_credits() {
    let world = CreditWorld::build(500).await;
    world.load(PLAN).await;
    world.end_period();
    start_plan(&world, "pro").await;
    let wait = world.load("/plan/ideas").await["wait"].clone();
    assert_eq!(wait["has_bigger_plan"], false);
    let plan = world.load(PLAN).await;
    assert_eq!(wait["opens_at"], plan["subscription"]["next_bill_at"]);
}
