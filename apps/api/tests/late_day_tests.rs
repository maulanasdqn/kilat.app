#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use chrono::{DateTime, Days, Duration, Utc};
use common::post_world::PostWorld;
use kilat_api::http::marketing::post_letters::send_daily_mails;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_plan::PostPlan;
use kilat_core::domain::post_port::PostRepository;
use serde_json::{json, Value};

const EMAIL: &str = "first@example.com";
const LATE: (Method, &str) = (Method::GET, "/plan/late?time_zone=UTC");

async fn create_planned(world: &PostWorld, days: i64) -> String {
    let post = world.create_post(json!({ "idea": "Fresh beans" })).await;
    let id = post["id"].as_str().unwrap().to_string();
    let words = json!({ "first_line": "Fresh beans", "text": "Ours do.", "last_line": "" });
    let path = format!("/posts/{id}/words");
    world.send((Method::PUT, path.as_str()), words).await;
    let body = json!({ "places": ["instagram"], "time": { "kind": "hour" }, "time_zone": "UTC" });
    let path = format!("/posts/{id}/plan");
    let planned = world.send((Method::POST, path.as_str()), body).await;
    assert_eq!(planned.status, StatusCode::OK);
    if days > 0 {
        move_back(world, (&id, days)).await;
    }
    id
}

async fn move_back(world: &PostWorld, (id, days): (&str, i64)) {
    let path = format!("/posts/{id}");
    let answer = world.send((Method::GET, path.as_str()), Value::Null).await;
    let post: Post = serde_json::from_value(answer.json).unwrap();
    let day = Utc::now().date_naive() - Days::new(u64::try_from(days).unwrap());
    let goes_out_at = day.and_hms_opt(17, 0, 0).unwrap().and_utc();
    let plan = PostPlan {
        goes_out_at,
        ..post.plan.clone().unwrap()
    };
    world
        .posts
        .save_post(&post.build_planned(plan))
        .await
        .unwrap();
}

fn build_day(row: &Value, time: &str) -> Value {
    json!({ "id": row["post"]["id"], "date": row["time"]["date"], "time": time })
}

#[tokio::test]
async fn move_late_posts_together() {
    let world = PostWorld::build().await;
    let second = create_planned(&world, 19).await;
    let first = create_planned(&world, 20).await;
    let rows = world.send(LATE, Value::Null).await.json;
    let ids: Vec<&str> = rows
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["post"]["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, [first.as_str(), second.as_str()]);
    assert_eq!(rows[0]["post"]["is_late"], true);
    assert_eq!(rows[0]["time"]["day"], "tomorrow");
    assert_eq!(rows[1]["time"]["time"], "17:00");
    let old = json!({ "id": second, "date": "2020-01-01", "time": "17:00" });
    let save = async |posts: Value| {
        let call = (Method::POST, "/plan/late");
        world.send(call, json!({ "posts": posts })).await.status
    };
    let wrong = save(json!([build_day(&rows[0], "17:00"), old])).await;
    assert_eq!(wrong, StatusCode::BAD_REQUEST);
    let still = world.send(LATE, Value::Null).await.json;
    assert_eq!(still.as_array().unwrap().len(), 2);
    let days = json!([build_day(&rows[0], "09:30"), build_day(&rows[1], "17:00")]);
    assert_eq!(save(days.clone()).await, StatusCode::NO_CONTENT);
    assert_eq!(world.send(LATE, Value::Null).await.json, json!([]));
    let path = format!("/posts/{first}");
    let read = async || world.send((Method::GET, &path), Value::Null).await.json;
    assert_eq!(read().await["plan_time"]["time"], "09:30");
    let again = json!([build_day(&rows[0], "11:00")]);
    assert_eq!(save(again).await, StatusCode::NO_CONTENT);
    assert_eq!(read().await["plan_time"]["time"], "09:30");
}

#[tokio::test]
async fn read_name_of_day() {
    let world = PostWorld::build().await;
    let read = async |date: &str| {
        let path = format!("/plan/time?date={date}&time=18:00&time_zone=UTC");
        world.send((Method::GET, path.as_str()), Value::Null).await
    };
    let tomorrow = Utc::now().date_naive() + Days::new(1);
    let answer = read(&tomorrow.to_string()).await;
    assert_eq!(answer.json["day"], "tomorrow");
    assert_eq!(read("2020-01-01").await.status, StatusCode::BAD_REQUEST);
}

fn build_morning(days: i64) -> DateTime<Utc> {
    let day = (Utc::now() + Duration::days(days)).date_naive();
    day.and_hms_opt(8, 30, 0).unwrap().and_utc()
}

#[tokio::test]
async fn send_one_still_mail() {
    let world = PostWorld::build().await;
    let accounts = &world.accounts;
    accounts.accept_email_link(EMAIL, &world.cookie).await;
    create_planned(&world, 3).await;
    create_planned(&world, 2).await;
    let list_subjects = async |days: i64| {
        let count = accounts.mailer.list_mails().len();
        let sent = send_daily_mails(&accounts.state, build_morning(days)).await;
        sent.unwrap();
        let mails = accounts.mailer.list_mails().split_off(count);
        mails
            .into_iter()
            .map(|mail| mail.subject)
            .collect::<Vec<_>>()
    };
    let first = list_subjects(1).await;
    assert_eq!(first.len(), 1);
    assert!(first[0].contains("1 more post"), "{first:?}");
    for days in 2..8 {
        assert_eq!(list_subjects(days).await, Vec::<String>::new(), "{days}");
    }
    let still = list_subjects(8).await;
    assert_eq!(still.len(), 1);
    assert!(still[0].ends_with("our 2 posts still wait"), "{still:?}");
    for days in [9, 16, 30] {
        assert_eq!(list_subjects(days).await, Vec::<String>::new(), "{days}");
    }
    let body = json!({ "kind": "daily", "is_on": false });
    world.send((Method::PUT, "/account/mails"), body).await;
    create_planned(&world, 1).await;
    assert_eq!(list_subjects(45).await, Vec::<String>::new());
}
