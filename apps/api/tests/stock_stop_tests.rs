#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use chrono::{DateTime, Duration, Utc};
use common::post_world::PostWorld;
use kilat_api::http::marketing::plan_turns::send_reminders;
use kilat_api::http::marketing::post_prices::stock_stops::{read_planned, read_waiting};
use kilat_core::domain::post::Post;
use kilat_core::domain::post_port::PostRepository;
use serde_json::{json, Value};

fn set_shop(world: &PostWorld, is_sold_out: bool) {
    let page = json!({ "script": {
        "price": "14.00", "choices": "", "is_sold_out": is_sold_out,
    } });
    *world.accounts.jobs.extracted.lock().unwrap() = Some(page);
}

async fn load(world: &PostWorld, path: &str) -> Value {
    world.send((Method::GET, path), Value::Null).await.json
}

async fn load_post(world: &PostWorld, post: &Value) -> Value {
    let path = format!("/posts/{}", post["id"].as_str().unwrap());
    load(world, &path).await
}

async fn save_moment(world: &PostWorld, post: &Value, moment: DateTime<Utc>) {
    save_kind(world, (post, &json!({})), moment).await;
}

async fn save_kind(world: &PostWorld, (post, kind): (&Value, &Value), moment: DateTime<Utc>) {
    let mut known = load_post(world, post).await;
    for (name, part) in kind.as_object().unwrap() {
        known[name] = part.clone();
    }
    let mut saved: Post = serde_json::from_value(known).unwrap();
    saved.plan.as_mut().unwrap().goes_out_at = moment;
    saved.product.price_read_at = None;
    world.posts.save_post(&saved).await.unwrap();
}

async fn create_plan(world: &PostWorld, post: &Value) -> Value {
    let plan = json!({ "places": ["instagram"], "time_zone": "America/New_York",
        "time": { "kind": "tomorrow" } });
    let planned = world.update_post(post, ("plan", plan)).await.json;
    assert!(planned["plan"].is_object(), "{planned}");
    planned
}

async fn build_stopped(world: &PostWorld) -> Value {
    build_stopped_kind(world, &json!({})).await
}

async fn build_stopped_kind(world: &PostWorld, kind: &Value) -> Value {
    world
        .accounts
        .accept_email_link("first@example.com", &world.cookie)
        .await;
    let post = world.create_post(json!({ "idea": "Fresh beans" })).await;
    let words = json!({ "first_line": "Fresh beans.", "text": "Ours do.", "last_line": "" });
    let path = format!("/posts/{}/words", post["id"].as_str().unwrap());
    let post = world.send((Method::PUT, path.as_str()), words).await.json;
    create_plan(world, &post).await;
    let now = Utc::now();
    save_kind(world, (&post, kind), now + Duration::minutes(20)).await;
    set_shop(world, true);
    read_planned(&world.accounts.state, now).await.unwrap();
    load_post(world, &post).await
}

async fn save_choice(world: &PostWorld, post: &Value, choice: &str) -> Value {
    let body = json!({ "choice": choice });
    let saved = world.update_post(post, ("stock", body)).await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.json);
    saved.json
}

async fn list_tasks(world: &PostWorld) -> Vec<Value> {
    let page = load(world, "/posts/waiting").await;
    let rows = page.as_array().unwrap().iter();
    rows.map(|row| row["task"].clone()).collect()
}

#[tokio::test]
async fn stop_sold_out_post() {
    let world = PostWorld::build().await;
    let post = build_stopped(&world).await;
    assert_eq!(post["stock_stop"]["step"], "open", "{post}");
    assert_eq!(post["claims"], json!([]));
    assert_eq!(list_tasks(&world).await, [json!("sold_out")]);
    let early = save_moment(&world, &post, Utc::now() - Duration::minutes(1));
    early.await;
    send_reminders(&world.accounts.state, Utc::now())
        .await
        .unwrap();
    let mails = world.accounts.mailer.list_mails();
    let mail = mails.last().unwrap();
    assert_eq!(mail.subject, "Glow: Coffee grinder is sold out");
}

#[tokio::test]
async fn stop_each_kind() {
    let now = Utc::now();
    let card = json!({ "state": "ready", "is_used": true, "started_at": now, "updated_at": now });
    for kind in [
        json!({ "article": { "headings": ["Why fresh beans"] } }),
        json!({ "carousel": card }),
        json!({ "video": { "sentences": ["Fresh beans each week."] } }),
    ] {
        let world = PostWorld::build().await;
        let post = build_stopped_kind(&world, &kind).await;
        assert_eq!(post["stock_stop"]["step"], "open", "{kind}");
        assert_eq!(list_tasks(&world).await, [json!("sold_out")], "{kind}");
        let sent = save_choice(&world, &post, "anyway").await;
        assert_eq!(sent["stock_stop"]["step"], "anyway", "{kind}");
    }
}

#[tokio::test]
async fn wait_for_stock() {
    let world = PostWorld::build().await;
    let post = build_stopped(&world).await;
    let post = save_choice(&world, &post, "wait").await;
    assert!(post["plan"].is_null());
    assert!(list_tasks(&world).await.is_empty());
    let state = &world.accounts.state;
    set_shop(&world, false);
    read_waiting(state, Utc::now()).await.unwrap();
    assert_eq!(load_post(&world, &post).await["stock_stop"]["step"], "wait");
    let count = world.accounts.mailer.list_mails().len();
    for _ in 0..2 {
        let later = Utc::now() + Duration::hours(25);
        read_waiting(state, later).await.unwrap();
    }
    let mails = world.accounts.mailer.list_mails();
    assert_eq!(mails.len(), count + 1);
    assert_eq!(mails[count].subject, "Glow: Coffee grinder is back");
    assert_eq!(list_tasks(&world).await, [json!("back")]);
    let planned = create_plan(&world, &post).await;
    assert!(planned["stock_stop"].is_null(), "{planned}");
}

#[tokio::test]
async fn send_post_anyway() {
    let world = PostWorld::build().await;
    let post = build_stopped(&world).await;
    let post = save_choice(&world, &post, "anyway").await;
    assert!(post["plan"].is_object());
    let now = Utc::now();
    save_moment(&world, &post, now + Duration::minutes(25)).await;
    read_planned(&world.accounts.state, now).await.unwrap();
    assert_eq!(
        load_post(&world, &post).await["stock_stop"]["step"],
        "anyway"
    );
    let body = json!({ "choice": "wait" });
    let again = world.update_post(&post, ("stock", body)).await;
    assert_eq!(again.status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn stop_before_write() {
    let world = PostWorld::build().await;
    set_shop(&world, true);
    let call = (Method::POST, "/posts");
    let started = world.send(call, json!({ "idea": "Fresh beans" })).await;
    let id = started.json["id"].as_str().unwrap().to_string();
    let post = world.wait_for_post(&id).await;
    assert_eq!(post["state"], "failed", "{post}");
    let question = "Coffee grinder is sold out in your shop. Write about it anyway?";
    assert_eq!(post["problem"], question);
    let own = load(&world, "/posts/products").await;
    assert_eq!(own["products"][0]["title"], "House Blend 250 g");
    assert_eq!(own["products"][1]["is_sold_out"], json!(true), "{own}");
    let path = format!("/posts/{id}/changes");
    let again = json!({ "change": "again" });
    world.send((Method::POST, path.as_str()), again).await;
    assert_eq!(world.wait_for_post(&id).await["state"], "ready");
}

#[tokio::test]
async fn save_stock_of_product() {
    let world = PostWorld::build().await;
    let post = build_stopped(&world).await;
    let title = post["product"]["title"].as_str().unwrap().to_string();
    let own = load(&world, "/posts/products").await;
    assert_eq!(own["products"][1]["title"], title.as_str());
    assert_eq!(own["products"][1]["is_sold_out"], json!(true), "{own}");
}
