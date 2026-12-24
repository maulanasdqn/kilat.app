#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use chrono::{Duration, Utc};
use common::account_world::{AccountWorld, Answer, PASSWORD};
use kilat_core::domain::source_search::SearchOutcome;
use serde_json::{json, Value};

const FIRST: &str = "sam@example.com";
const SECOND: &str = "kim@example.com";
const WRONG: &str = "sma@example.com";

async fn read_followed(world: &AccountWorld, cookie: &str) -> Value {
    let call = (Method::GET, "/brands/followed");
    world.send(call, Some(cookie), Value::Null).await.json
}

async fn send_address(world: &AccountWorld, cookie: &str, domain: &str) -> Answer {
    let body = json!({ "domain": domain });
    let call = (Method::POST, "/shops/tracked");
    world.send(call, Some(cookie), body).await
}

#[tokio::test]
async fn start_after_confirmed_email() {
    let world = AccountWorld::build().await;
    let first = world.create_person_session(FIRST).await;
    let second = world.create_person_session(SECOND).await;
    let known = send_address(&world, &first, "glow.com").await;
    assert_eq!(known.status, StatusCode::OK);
    let followed = read_followed(&world, &first).await;
    assert_eq!(followed[0]["brand"], json!("Glow"));
    let new = send_address(&world, &first, "newshop.example").await;
    assert_eq!(new.status, StatusCode::ACCEPTED);
    assert_eq!(new.json["waiting_for"], json!("newshop.example"));
    let wrong = send_address(&world, &first, "no shop").await;
    assert_eq!(wrong.status, StatusCode::BAD_REQUEST);
    world.save_shop("newshop.example").await;
    let answer = world.accept_email_link(FIRST, &first).await;
    assert_eq!(answer["followed"], json!(["newshop.example"]));
    let followed = read_followed(&world, &first).await;
    assert_eq!(followed.as_array().map(Vec::len), Some(2));
    send_address(&world, &second, "other.example").await;
    let other = world.accept_email_link(SECOND, &second).await;
    assert_eq!(other["followed"], json!([]));
    assert_eq!(other["waiting"], json!(["other.example"]));
}

#[tokio::test]
async fn reject_too_many_wishes() {
    let world = AccountWorld::build().await;
    let cookie = world.create_person_session(FIRST).await;
    for index in 0..20 {
        let domain = format!("shop{index}.example");
        let answer = send_address(&world, &cookie, &domain).await;
        assert_eq!(answer.status, StatusCode::ACCEPTED);
    }
    let more = send_address(&world, &cookie, "shop20.example").await;
    assert_eq!(more.status, StatusCode::PAYMENT_REQUIRED);
    let same = send_address(&world, &cookie, "shop3.example").await;
    assert_eq!(same.status, StatusCode::ACCEPTED);
}

#[tokio::test]
async fn update_wrong_email() {
    let world = AccountWorld::build().await;
    let cookie = world.create_person_session(WRONG).await;
    world.create_person_session(SECOND).await;
    let old_token = world.read_token(WRONG);
    let call = || (Method::POST, "/account/email");
    let used = world
        .send(call(), Some(&cookie), json!({ "email": SECOND }))
        .await;
    assert_eq!(used.status, StatusCode::CONFLICT);
    let bad = world
        .send(call(), Some(&cookie), json!({ "email": "sam" }))
        .await;
    assert_eq!(bad.status, StatusCode::BAD_REQUEST);
    let saved = world
        .send(
            call(),
            Some(&cookie),
            json!({ "email": " Sam@Example.com " }),
        )
        .await;
    assert_eq!(saved.status, StatusCode::OK);
    assert_eq!(saved.json["email"], json!(FIRST));
    let confirm = (Method::POST, "/account/confirmation");
    let old = world
        .send(confirm, Some(&cookie), json!({ "token": old_token }))
        .await;
    assert_eq!(old.status, StatusCode::BAD_REQUEST);
    world.accept_email_link(FIRST, &cookie).await;
    let late = world
        .send(call(), Some(&cookie), json!({ "email": WRONG }))
        .await;
    assert_eq!(late.status, StatusCode::BAD_REQUEST);
    let body = json!({ "email": FIRST, "password": PASSWORD });
    let opened = world
        .send((Method::POST, "/account/session"), None, body)
        .await;
    assert_eq!(opened.status, StatusCode::OK);
}

#[tokio::test]
async fn list_shops_for_brand() {
    let world = AccountWorld::build().await;
    let cookie = world.create_person_session(FIRST).await;
    let list = |path: &'static str| world.send((Method::GET, path), Some(&cookie), Value::Null);
    let all = list("/shops?for_brand=true").await;
    assert_eq!(all.json["pagination"]["total"], json!(1));
    let told = json!({ "name": "Northbeam", "offer": "Coffee beans" });
    world
        .send((Method::POST, "/brand/told"), Some(&cookie), told)
        .await;
    for (path, total) in [
        ("/shops?for_brand=true", 0),
        ("/shops?sells=glow", 1),
        ("/shops?sells=Yoga%20mats", 0),
        ("/shops", 1),
    ] {
        let page = list(path).await;
        assert_eq!(page.json["pagination"]["total"], json!(total), "{path}");
    }
}

#[tokio::test]
async fn list_waiting_shop_states() {
    let world = AccountWorld::build().await;
    let cookie = world.create_person_session(FIRST).await;
    let known = send_address(&world, &cookie, "https://www.glow.com/a").await;
    assert_eq!(known.status, StatusCode::OK);
    send_address(&world, &cookie, "www.north-cup.example").await;
    let list = || world.send((Method::GET, "/shops/waiting"), Some(&cookie), Value::Null);
    let row = |state: &str| json!([{ "domain": "north-cup.example", "name": "North Cup", "state": state }]);
    assert_eq!(list().await.json, row("email"));
    world.accept_email_link(FIRST, &cookie).await;
    assert_eq!(list().await.json, row("reading"));
    world.save_shop("north-cup.example").await;
    assert_eq!(list().await.json, json!([]));
    let followed = read_followed(&world, &cookie).await;
    assert_eq!(followed.as_array().map(Vec::len), Some(2));
    let new = send_address(&world, &cookie, "other.example").await;
    assert_eq!(new.json["is_reading"], json!(true));
    let path = "/shops/waiting?domain=other.example";
    let gone = world.send((Method::DELETE, path), Some(&cookie), Value::Null);
    assert_eq!(gone.await.status, StatusCode::NO_CONTENT);
    assert_eq!(list().await.json, json!([]));
}

#[tokio::test]
async fn show_shop_read_problem() {
    let world = AccountWorld::build().await;
    let cookie = world.create_person_session(FIRST).await;
    world.accept_email_link(FIRST, &cookie).await;
    send_address(&world, &cookie, "north-cup.example").await;
    let now = Utc::now();
    for (outcome, state, is_daily) in [
        (
            SearchOutcome::build_failed(Some(Duration::minutes(5)), now),
            "reading",
            false,
        ),
        (SearchOutcome::build_failed(None, now), "no_answer", true),
        (SearchOutcome::build_found(0), "failed", false),
    ] {
        world.save_shop_read("north-cup.example", &outcome).await;
        let call = (Method::GET, "/shops/waiting");
        let list = world.send(call, Some(&cookie), Value::Null).await.json;
        assert_eq!(list[0]["state"], json!(state));
        let domains = world.read_domains().await;
        assert_eq!(domains.contains("north-cup.example"), is_daily, "{state}");
    }
}

#[tokio::test]
async fn show_name_follow_on_shop() {
    let world = AccountWorld::build().await;
    let cookie = world.create_person_session(FIRST).await;
    let send = |call, body| world.send(call, Some(&cookie), body);
    let follow = (Method::POST, "/brands/followed");
    send(follow, json!({ "brand": "glow" })).await;
    let page = send((Method::GET, "/shops"), Value::Null).await;
    assert_eq!(page.json["data"][0]["is_tracked"], json!(true));
    let path = format!("/shops/{}/tracked", world.shop.id);
    let gone = send((Method::DELETE, path.as_str()), Value::Null).await;
    assert_eq!(gone.json["is_tracked"], json!(false));
    let page = send((Method::GET, "/shops"), Value::Null).await;
    assert_eq!(page.json["data"][0]["is_tracked"], json!(false));
}
