#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use chrono::{Duration, Utc};
use common::post_world::PostWorld;
use kilat_api::http::marketing::plan_turns::send_search_news;
use kilat_core::domain::source_search::{SearchOutcome, SearchTopic, META_SOURCE};
use serde_json::{json, Value};
use uuid::Uuid;

const PLACE: &str = "/searches?word=coffee%20grinder&country=US";

async fn build_world() -> PostWorld {
    let world = PostWorld::build().await;
    let accounts = &world.accounts;
    accounts
        .accept_email_link("first@example.com", &world.cookie)
        .await;
    world
}

async fn save_phone(world: &PostWorld) {
    let address = "https://phones.test/one";
    let phone = json!({ "address": address, "public_key": "key", "secret": "secret" });
    let answer = world.send((Method::PUT, "/account/phone"), phone).await;
    assert_eq!(answer.status, StatusCode::OK);
}

async fn start_search(world: &PostWorld) {
    let body = json!({ "word": "coffee grinder", "country": "US" });
    let view = world.send((Method::POST, "/searches"), body).await.json;
    assert_eq!(view["sources"][0]["state"], "running", "{view}");
}

async fn save_result(world: &PostWorld, outcome: SearchOutcome) {
    let state = &world.accounts.state;
    let catalog_id = state.accounts.find_catalog_id().unwrap();
    let topic = SearchTopic::build(META_SOURCE, "coffee grinder", Some("US"));
    let searches = &state.marketing.brand_state.searches;
    let job_id = Uuid::new_v4();
    let job = (&topic, job_id);
    searches.save_search_job(catalog_id, job).await.unwrap();
    searches.save_outcome(job_id, &outcome).await.unwrap();
}

async fn run_turn(world: &PostWorld, minutes: i64) -> (usize, usize) {
    let now = Utc::now() + Duration::minutes(minutes);
    send_search_news(&world.accounts.state, now).await.unwrap();
    let mails = world.accounts.mailer.list_mails();
    let mails = mails.iter().filter(|mail| mail.subject.contains("search"));
    (world.accounts.people.list_messages().len(), mails.count())
}

#[tokio::test]
async fn send_message_when_ready() {
    let world = build_world().await;
    save_phone(&world).await;
    start_search(&world).await;
    assert_eq!(run_turn(&world, 5).await, (0, 0));
    save_result(&world, SearchOutcome::build_found(0)).await;
    assert_eq!(run_turn(&world, 15).await, (1, 0));
    let messages = world.accounts.people.list_messages();
    let message = &messages[0].1;
    assert_eq!(message.title, "Your search for coffee grinder is ready");
    let path = "/explorer/looking?word=coffee%20grinder&country=US";
    assert_eq!(message.path, path);
    assert_eq!(run_turn(&world, 16).await, (1, 0));
}

#[tokio::test]
async fn send_mail_without_phone() {
    let world = build_world().await;
    start_search(&world).await;
    save_result(&world, SearchOutcome::build_found(0)).await;
    assert_eq!(run_turn(&world, 12).await, (0, 1));
    assert_eq!(run_turn(&world, 13).await, (0, 1));
}

#[tokio::test]
async fn stop_short_search_message() {
    let world = build_world().await;
    save_phone(&world).await;
    start_search(&world).await;
    save_result(&world, SearchOutcome::build_found(0)).await;
    assert_eq!(run_turn(&world, 0).await, (0, 0));
    assert_eq!(run_turn(&world, 15).await, (0, 0));
}

#[tokio::test]
async fn stop_message_after_look() {
    let world = build_world().await;
    save_phone(&world).await;
    start_search(&world).await;
    save_result(&world, SearchOutcome::build_found(0)).await;
    let view = world.send((Method::GET, PLACE), Value::Null).await.json;
    assert_eq!(view["sources"][0]["state"], "empty", "{view}");
    assert_eq!(run_turn(&world, 15).await, (0, 0));
}
