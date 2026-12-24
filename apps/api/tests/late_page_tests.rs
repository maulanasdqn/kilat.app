#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use chrono::{DateTime, Duration, Utc};
use common::credit_world::CreditWorld;
use kilat_api::http::marketing::late_bills::send_late_mails;
use kilat_core::domain::billing::{BillingStatus, Subscription};
use serde_json::{json, Value};

const LATE_BILL: &str = "/credits/late-bill";

async fn send(world: &CreditWorld, path: &str) -> (StatusCode, Value) {
    let body = json!({ "plan": "starter" });
    let answer = world.posts.send((Method::POST, path), body).await;
    (answer.status, answer.json)
}

async fn build_late_world() -> CreditWorld {
    let world = CreditWorld::build(500).await;
    world.load("/credits").await;
    world.end_period();
    let started = send(&world, "/credits/checkout").await;
    assert_eq!(started.0, StatusCode::OK);
    let period = world.credits.periods.lock().unwrap().clone();
    let owner = *period.keys().next().unwrap();
    let open = world.billing.load_open(owner).await.unwrap().unwrap();
    let status = BillingStatus::PastDue;
    let late = world.payments.save(Subscription { status, ..open });
    let saved = (&late, Utc::now());
    let rows = &world.billing.subscriptions;
    rows.save_subscription(owner, saved).await.unwrap();
    world
}

fn count_subjects(world: &CreditWorld, words: &str) -> usize {
    let mails = world.posts.accounts.mailer.list_mails();
    let own = mails
        .iter()
        .filter(|mail| mail.subject.to_lowercase().contains(words));
    own.count()
}

#[tokio::test]
async fn show_refused_payment() {
    let world = build_late_world().await;
    let bill = world.load(LATE_BILL).await;
    assert_eq!(
        (&bill["cents"], &bill["card_end"]),
        (&json!(4_900), &json!("4242"))
    );
    assert_eq!(bill["new_credits"], 2_000);
    assert_eq!(world.load("/credits/offers").await["is_late"], true);
    *world.payments.is_card_refused.lock().unwrap() = true;
    let (status, answer) = send(&world, LATE_BILL).await;
    assert_eq!(status, StatusCode::PAYMENT_REQUIRED, "{answer}");
    let (status, _) = send(&world, "/credits/card").await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(world.load(LATE_BILL).await, Value::Null);
    let plan = world.load("/credits").await;
    assert_eq!(plan["subscription"]["card_end"], "5555");
    assert_eq!(plan["subscription"]["status"], "active");
}

#[tokio::test]
async fn send_two_late_mails() {
    let world = build_late_world().await;
    let state = &world.posts.accounts.state;
    let bill = world.load(LATE_BILL).await;
    let stops_at: DateTime<Utc> = bill["stops_at"].as_str().unwrap().parse().unwrap();
    for hours in [240, 239, 23, 22, 0] {
        let now = stops_at - Duration::hours(hours);
        send_late_mails(state, now).await.unwrap();
    }
    assert_eq!(count_subjects(&world, "your bank did not accept"), 1);
    assert_eq!(count_subjects(&world, "your kilat plan stops"), 1);
    let mails = world.posts.accounts.mailer.list_mails();
    let last = mails.last().unwrap();
    assert!(last.text.contains("/settings/credits/payment"));
}

#[tokio::test]
async fn stop_late_plan() {
    let world = build_late_world().await;
    let body = json!({ "is_ending": true });
    let call = (Method::PUT, "/credits/ending");
    let answer = world.posts.send(call, body).await;
    assert_eq!(answer.status, StatusCode::NO_CONTENT);
    let plan = world.load("/credits").await;
    assert_eq!(plan["subscription"], Value::Null);
    assert_eq!(world.load(LATE_BILL).await, Value::Null);
    assert_eq!(world.load("/credits/offers").await["is_late"], false);
}
