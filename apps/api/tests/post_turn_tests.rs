#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::Method;
use chrono::{Duration, Utc};
use common::post_world::PostWorld;
use kilat_api::http::marketing::plan_turns::send_reminders;
use kilat_api::http::marketing::post_prices::stock_stops::read_planned;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_port::PostRepository;
use serde_json::{json, Value};

const ZONE: &str = "America/New_York";

async fn build_ready_post(world: &PostWorld, last_line: &str) -> Value {
    let post = world.create_post(json!({ "idea": "Fresh beans" })).await;
    let words = json!({ "first_line": "Fresh beans.", "text": "Ours do.", "last_line": last_line });
    let path = format!("/posts/{}/words", post["id"].as_str().unwrap());
    world.send((Method::PUT, path.as_str()), words).await.json
}

fn build_plan(places: &Value) -> Value {
    json!({ "places": places, "time_zone": ZONE, "is_half_day": true })
}

async fn save_due(world: &PostWorld, planned: &Value, minutes: i64) {
    let mut post: Post = serde_json::from_value(planned.clone()).unwrap();
    let plan = post.plan.as_mut().unwrap();
    plan.goes_out_at = Utc::now() + Duration::minutes(minutes);
    post.product.price_read_at = None;
    world.posts.save_post(&post).await.unwrap();
}

async fn read_week(world: &PostWorld, path: &str) -> Value {
    world.send((Method::GET, path), Value::Null).await.json
}

#[tokio::test]
async fn send_one_reminder() {
    let world = PostWorld::build().await;
    let state = world.accounts.state.clone();
    let post = build_ready_post(&world, "").await;
    let plan = || build_plan(&json!(["instagram"]));
    let planned = world.update_post(&post, ("plan", plan())).await.json;
    assert_eq!(planned["can_remind"], json!(false));
    world
        .accounts
        .accept_email_link("first@example.com", &world.cookie)
        .await;
    let planned = world.update_post(&post, ("plan", plan())).await.json;
    assert_eq!(planned["can_remind"], json!(true));
    let count = world.accounts.mailer.list_mails().len();
    save_due(&world, &planned, -1).await;
    for _ in 0..2 {
        send_reminders(&state, Utc::now()).await.unwrap();
    }
    let mails = world.accounts.mailer.list_mails();
    assert_eq!(mails.len(), count + 1);
    let mail = mails.last().unwrap();
    assert_eq!(
        (mail.to.as_str(), mail.subject.as_str()),
        (
            "first@example.com",
            "Glow: time to post “Fresh beans” on Instagram"
        )
    );
    let link = format!(
        "https://kilat.test/publish/{}",
        post["id"].as_str().unwrap()
    );
    assert!(mail.text.contains(&link), "{}", mail.text);
    assert!(mail.text.contains("You planned this post for "));
}

#[tokio::test]
async fn stop_changed_price_early() {
    let world = PostWorld::build().await;
    let state = world.accounts.state.clone();
    let post = build_ready_post(&world, "Take one bag for $14.").await;
    let plan = build_plan(&json!(["instagram"]));
    let planned = world.update_post(&post, ("plan", plan)).await.json;
    assert!(planned["plan"].is_object(), "{planned}");
    save_due(&world, &planned, 120).await;
    let path = format!("/posts/{}", post["id"].as_str().unwrap());
    read_planned(&state, Utc::now()).await.unwrap();
    assert_eq!(read_week(&world, &path).await["claims"], json!([]));
    save_due(&world, &planned, 121).await;
    let page = json!({ "script": { "price": "17.00", "choices": "" } });
    *world.accounts.jobs.extracted.lock().unwrap() = Some(page);
    read_planned(&state, Utc::now()).await.unwrap();
    let stopped = read_week(&world, &path).await;
    assert_eq!(
        stopped["claims"][0]["true_sentence"],
        "Take one bag for $17."
    );
    assert!(stopped["plan"].is_object());
}
