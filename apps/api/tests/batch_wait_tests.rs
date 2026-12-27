#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use std::sync::atomic::Ordering;

use axum::http::{Method, StatusCode};
use chrono::Utc;
use common::credit_world::{CreditWorld, EMAIL};
use common::post_world::build_product;
use common::weekly_world::{load_json, run_monday, save_weekly, wait_for_mail, WEEKLY};
use serde_json::{json, Value};
use uuid::Uuid;

const WRITING: &str = "/plan/writing";
const BRANDS: &str = "/account/brands";

async fn send(world: &CreditWorld, call: (Method, &str), body: Value) -> Value {
    let answer = world.posts.send(call, body).await;
    assert!(answer.status.is_success(), "{}", answer.json);
    answer.json
}

async fn start_brand(world: &CreditWorld, name: &str) {
    let site = json!({ "address": "glow.com" });
    send(world, (Method::POST, "/brand/site"), site).await;
    let brand = json!({ "step": "done", "name": name, "offer": "Coffee",
        "product_types": ["Coffee beans"], "countries": ["US"] });
    send(world, (Method::PUT, "/brand"), brand).await;
    let (status, view) = save_weekly(&world.posts, (3, json!(["instagram"]))).await;
    assert_eq!(status, StatusCode::OK, "{view}");
}

fn set_credits(world: &CreditWorld, granted: i64) {
    let mut periods = world.credits.periods.lock().unwrap();
    for period in periods.values_mut() {
        period.granted = granted;
    }
}

async fn split_credits(world: &CreditWorld, granted: i64) {
    let ids: Vec<Uuid> = world
        .credits
        .periods
        .lock()
        .unwrap()
        .keys()
        .copied()
        .collect();
    let rows = &world.billing.subscriptions;
    for id in &ids {
        let Some(paid) = rows.find_subscription(*id).await.unwrap() else {
            continue;
        };
        for other in &ids {
            let saved = rows.save_subscription(*other, (&paid, Utc::now())).await;
            saved.unwrap();
        }
    }
    let mut periods = world.credits.periods.lock().unwrap();
    let mut shared = periods.values().find(|row| row.is_paid()).unwrap().clone();
    shared.granted = granted;
    periods.values_mut().for_each(|row| *row = shared.clone());
}

async fn build_two_brands(granted: i64) -> CreditWorld {
    let world = CreditWorld::build(500).await;
    world.accept_email().await;
    let accounts = &world.posts.accounts;
    let shops = &accounts.state.marketing.shops;
    let draft = build_product("Dark Roast 1 kg", 3);
    let saved = shops.save_shop_product(&accounts.shop, &draft).await;
    saved.unwrap();
    start_brand(&world, "Northbeam").await;
    let call = (Method::POST, "/credits/checkout");
    send(&world, call, json!({ "plan": "pro", "is_today": true })).await;
    send(&world, (Method::POST, BRANDS), Value::Null).await;
    start_brand(&world, "Tally Jar").await;
    let ideas = load_json(&world.posts, "/plan/ideas").await;
    assert!(ideas["ideas"].as_array().unwrap().len() >= 3, "{ideas}");
    split_credits(&world, granted).await;
    world
}

async fn load_both(world: &CreditWorld) -> Vec<(Value, Value)> {
    let page = load_json(&world.posts, BRANDS).await;
    let mut found = Vec::new();
    for brand in page["brands"].as_array().unwrap() {
        let path = format!("{BRANDS}/{}/open", brand["id"].as_str().unwrap());
        send(world, (Method::POST, &path), Value::Null).await;
        let batch = run_monday(&world.posts, 0).await;
        let weekly = load_json(&world.posts, WEEKLY).await;
        assert_eq!(weekly["can_add"], false, "{weekly}");
        let last = weekly["last"].clone();
        found.push((batch, last));
    }
    found
}

#[tokio::test]
async fn wait_for_shared_credits() {
    let world = build_two_brands(310).await;
    run_monday(&world.posts, 0).await;
    let mails = [
        wait_for_mail(&world.posts, "Northbeam").await,
        wait_for_mail(&world.posts, "Tally Jar").await,
    ];
    for mail in mails {
        assert!(mail.contains("for credits. New credits come on "), "{mail}");
        assert!(!mail.contains("/settings/credits/empty"), "{mail}");
        assert!(!mail.contains("You used no credits"), "{mail}");
    }
    let found = load_both(&world).await;
    let mut ready = 0;
    for (batch, last) in &found {
        let count = batch["ready"].as_u64().unwrap();
        ready += count;
        assert_eq!(batch["rows"].as_array().unwrap().len(), 3);
        assert_eq!(batch["wait"]["count"], 3 - count, "{batch}");
        assert_eq!(batch["wait"]["brands"], 2);
        assert_eq!(batch["wait"]["can_add"], false);
        assert_eq!(
            (&last["made"], &last["reason"]),
            (&json!(count), &json!("credits"))
        );
        let rows = batch["rows"].as_array().unwrap();
        assert!(rows.iter().all(|row| row["state"] != "failed"), "{batch}");
    }
    assert_eq!(ready, 4);
}

#[tokio::test]
async fn write_rest_after_credits() {
    let world = CreditWorld::build(100).await;
    world.accept_email().await;
    save_weekly(&world.posts, (2, json!(["instagram"]))).await;
    let batch = run_monday(&world.posts, 0).await;
    assert_eq!(
        (&batch["ready"], &batch["wait"]["open"]),
        (&json!(1), &json!(0))
    );
    assert_eq!(batch["wait"]["can_add"], true);
    let mail = wait_for_mail(&world.posts, "1 of your 2 posts").await;
    assert!(mail.contains("1 post waits for credits"), "{mail}");
    assert!(!mail.contains("New credits come"), "{mail}");
    assert!(mail.contains("/settings/credits/empty?post=writing"));
    let call = || (Method::POST, "/plan/writing/waiting");
    let early = world.posts.send(call(), Value::Null).await;
    assert_eq!(early.status, StatusCode::PAYMENT_REQUIRED);
    set_credits(&world, 500);
    let wait = load_json(&world.posts, WRITING).await["wait"].clone();
    assert_eq!(
        (&wait["open"], &wait["post_credits"]),
        (&json!(1), &json!(74))
    );
    send(&world, call(), Value::Null).await;
    let batch = run_monday(&world.posts, 0).await;
    assert_eq!((&batch["ready"], &batch["wait"]), (&json!(2), &Value::Null));
    let last = load_json(&world.posts, WEEKLY).await["last"].clone();
    assert_eq!((&last["made"], &last["reason"]), (&json!(2), &Value::Null));
}

#[tokio::test]
async fn show_owner_to_editor() {
    let world = CreditWorld::build(100).await;
    world.accept_email().await;
    save_weekly(&world.posts, (2, json!(["instagram"]))).await;
    run_monday(&world.posts, 0).await;
    let accounts = &world.posts.accounts;
    let editor = accounts.create_person_session("tess@example.com").await;
    accounts.people.join_workspace(("tess@example.com", EMAIL));
    let call = (Method::GET, WRITING);
    let batch = accounts.send(call, Some(&editor), Value::Null).await.json;
    assert_eq!(batch["wait"]["owner"], EMAIL, "{batch}");
}

#[tokio::test]
async fn wait_after_lost_post() {
    let world = CreditWorld::build(74).await;
    world.accept_email().await;
    world.posts.writer.is_broken.store(true, Ordering::Relaxed);
    save_weekly(&world.posts, (1, json!(["instagram"]))).await;
    let batch = run_monday(&world.posts, 0).await;
    assert_eq!(
        (&batch["rows"][0]["state"], &batch["wait"]),
        (&json!("failed"), &Value::Null)
    );
    set_credits(&world, 10);
    let batch = load_json(&world.posts, WRITING).await;
    let row = &batch["rows"][0];
    assert_eq!(
        (&row["state"], &row["problem"]),
        (&json!("waiting"), &Value::Null)
    );
    assert_eq!(batch["wait"]["count"], 1);
}

#[tokio::test]
async fn wait_in_own_week() {
    let world = CreditWorld::build(222).await;
    world.accept_email().await;
    let names = ["Fresh beans", "A slow morning", "Two cups"];
    let ideas = names.map(|name| json!({ "title": name, "idea": name, "theme": name }));
    let call = (Method::POST, WRITING);
    send(&world, call, json!({ "ideas": ideas })).await;
    set_credits(&world, 80);
    let batch = run_monday(&world.posts, 0).await;
    let states: Vec<&Value> = batch["rows"].as_array().unwrap().iter().collect();
    assert!(states.iter().all(|row| row["state"] != "failed"), "{batch}");
    assert_eq!(batch["ready"], 1, "{batch}");
    assert_eq!(batch["wait"]["count"], 2);
}
