#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use std::time::Duration as WaitTime;

use axum::http::{Method, StatusCode};
use chrono::{DateTime, Datelike, Duration, Utc, Weekday};
use common::credit_world::CreditWorld;
use common::post_world::PostWorld;
use kilat_api::http::marketing::weekly::turns::start_weekly_posts;
use serde_json::{json, Value};

const EMAIL: &str = "first@example.com";
const WEEKLY: &str = "/plan/weekly";

fn find_monday(weeks: i64) -> DateTime<Utc> {
    let mut day = Utc::now().date_naive() + Duration::days(1);
    while day.weekday() != Weekday::Mon {
        day += Duration::days(1);
    }
    let day = day + Duration::weeks(weeks);
    day.and_hms_opt(8, 30, 0).unwrap().and_utc()
}

async fn build_confirmed() -> PostWorld {
    let world = PostWorld::build().await;
    let accounts = &world.accounts;
    accounts.accept_email_link(EMAIL, &world.cookie).await;
    world
}

async fn save_weekly(world: &PostWorld, (count, places): (usize, Value)) -> (StatusCode, Value) {
    let body = json!({ "count": count, "places": places, "time_zone": "UTC" });
    let answer = world.send((Method::PUT, WEEKLY), body).await;
    (answer.status, answer.json)
}

async fn load_json(world: &PostWorld, path: &str) -> Value {
    let answer = world.send((Method::GET, path), Value::Null).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
    answer.json
}

async fn run_monday(world: &PostWorld, weeks: i64) -> Value {
    let state = &world.accounts.state;
    start_weekly_posts(state, find_monday(weeks)).await.unwrap();
    for _ in 0..400 {
        let batch = load_json(world, "/plan/writing").await;
        if batch["is_running"] != true {
            return batch;
        }
        tokio::time::sleep(WaitTime::from_millis(5)).await;
    }
    panic!("The posts are not ready.");
}

async fn wait_for_mail(world: &PostWorld) -> String {
    for _ in 0..400 {
        let mails = world.accounts.mailer.list_mails();
        if let Some(mail) = mails.iter().find(|mail| mail.subject.contains("ready")) {
            return format!("{}\n{}", mail.subject, mail.text);
        }
        tokio::time::sleep(WaitTime::from_millis(5)).await;
    }
    panic!("No email came.");
}

#[tokio::test]
async fn write_posts_each_monday() {
    let world = build_confirmed().await;
    let view = load_json(&world, WEEKLY).await;
    assert_eq!((&view["is_on"], &view["count"]), (&json!(false), &json!(3)));
    assert_eq!(run_monday(&world, 0).await, Value::Null);
    let (status, view) = save_weekly(&world, (1, json!(["tiktok"]))).await;
    assert_eq!(status, StatusCode::OK, "{view}");
    assert_eq!(view["is_on"], true);
    assert_eq!(view["next"]["date"], json!(find_monday(0).date_naive()));
    let batch = run_monday(&world, 0).await;
    assert_eq!(
        (&batch["ready"], batch["rows"].as_array().unwrap().len()),
        (&json!(1), 1)
    );
    let mail = wait_for_mail(&world).await;
    assert!(mail.contains("your post is ready"), "{mail}");
    assert!(mail.contains("because kilat makes your posts each week"));
    let review = load_json(&world, "/posts/review?time_zone=UTC").await;
    assert_eq!(review["places"], json!(["tiktok"]));
    let planned = &review["posts"][0]["plan"];
    assert_eq!(*planned, Value::Null);
    run_monday(&world, 0).await;
    assert_eq!(world.writer.requests.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn wait_for_old_posts() {
    let world = build_confirmed().await;
    save_weekly(&world, (1, json!(["instagram"]))).await;
    run_monday(&world, 0).await;
    run_monday(&world, 1).await;
    assert_eq!(world.writer.requests.lock().unwrap().len(), 1);
    let last = load_json(&world, WEEKLY).await["last"].clone();
    assert_eq!(
        (&last["made"], &last["reason"]),
        (&json!(0), &json!("waiting"))
    );
}

#[tokio::test]
async fn write_nothing_after_stop() {
    let world = build_confirmed().await;
    save_weekly(&world, (2, json!(["instagram"]))).await;
    let stop = world.send((Method::DELETE, WEEKLY), Value::Null).await;
    assert_eq!(stop.status, StatusCode::NO_CONTENT);
    assert_eq!(load_json(&world, WEEKLY).await["is_on"], false);
    assert_eq!(run_monday(&world, 0).await, Value::Null);
    assert!(world.writer.requests.lock().unwrap().is_empty());
}

#[tokio::test]
async fn reject_wrong_start() {
    let world = PostWorld::build().await;
    let (status, _) = save_weekly(&world, (3, json!(["instagram"]))).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let world = build_confirmed().await;
    for (count, places) in [(0, json!(["x"])), (5, json!(["x"])), (3, json!([]))] {
        let (status, _) = save_weekly(&world, (count, places)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }
    let (status, _) = save_weekly(&world, (3, json!(["wordpress"]))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn write_fewer_posts() {
    let world = CreditWorld::build(100).await;
    world.accept_email().await;
    let posts = &world.posts;
    let (_, view) = save_weekly(posts, (2, json!(["instagram"]))).await;
    assert_eq!(
        (&view["post_credits"], &view["posts_left"]),
        (&json!(74), &json!(1))
    );
    let batch = run_monday(posts, 0).await;
    assert_eq!(batch["rows"].as_array().unwrap().len(), 1);
    let last = load_json(posts, WEEKLY).await["last"].clone();
    assert_eq!(
        (&last["made"], &last["reason"]),
        (&json!(1), &json!("credits"))
    );
    let mail = wait_for_mail(posts).await;
    assert!(
        mail.contains("You had credits for 1 this week, not 2"),
        "{mail}"
    );
    assert_eq!(world.load("/credits").await["credits_left"], 26);
}
