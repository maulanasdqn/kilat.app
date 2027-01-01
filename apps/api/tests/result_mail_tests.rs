#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use chrono::{DateTime, Datelike, Duration, Utc, Weekday};
use common::post_world::PostWorld;
use kilat_api::http::marketing::week_mails::send_week_mails;
use kilat_core::domain::mail_port::Mail;
use serde_json::{json, Value};

const EMAIL: &str = "first@example.com";

fn find_next_monday() -> DateTime<Utc> {
    let mut day = Utc::now().date_naive() + Duration::days(1);
    while day.weekday() != Weekday::Mon {
        day += Duration::days(1);
    }
    day.and_hms_opt(8, 30, 0).unwrap().and_utc()
}

async fn build_reader() -> PostWorld {
    let world = PostWorld::build().await;
    world.accounts.accept_email_link(EMAIL, &world.cookie).await;
    let zone = world.send((Method::GET, "/posts/waiting?time_zone=UTC"), Value::Null);
    assert_eq!(zone.await.status, StatusCode::OK);
    world
}

async fn save_result(world: &PostWorld) {
    let post = world.create_post(json!({ "idea": "Fresh beans" })).await;
    let words = json!({ "first_line": "Is it fresh?", "text": "Ours is.", "last_line": "" });
    let path = format!("/posts/{}/words", post["id"].as_str().unwrap());
    let changed = world.send((Method::PUT, &path), words).await;
    assert_eq!(changed.status, StatusCode::OK, "{}", changed.json);
    let plan = json!({ "places": ["instagram"], "time_zone": "UTC" });
    let planned = world.update_post(&post, ("plan", plan)).await;
    assert_eq!(planned.status, StatusCode::OK, "{}", planned.json);
    let body = json!({ "place": "instagram" });
    let posted = world.update_post(&post, ("posted", body)).await;
    assert_eq!(posted.status, StatusCode::OK, "{}", posted.json);
    let page = world.send((Method::GET, "/results?max=5"), Value::Null);
    let page = page.await.json;
    let row = &page["rows"][0];
    let find = |key: &str| row[key].as_str().unwrap();
    let path = format!("/results/{}/{}", find("post_id"), find("turn"));
    let numbers = json!({ "views": 4820, "comments": 41 });
    let saved = world.send((Method::PUT, &path), numbers).await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.json);
}

async fn list_new_mails(world: &PostWorld, now: DateTime<Utc>) -> Vec<Mail> {
    let count = world.accounts.mailer.list_mails().len();
    send_week_mails(&world.accounts.state, now).await.unwrap();
    world.accounts.mailer.list_mails().split_off(count)
}

#[tokio::test]
async fn send_result_on_monday() {
    let world = build_reader().await;
    save_result(&world).await;
    let monday = find_next_monday();
    let mails = list_new_mails(&world, monday).await;
    assert_eq!(mails.len(), 1);
    let mail = &mails[0];
    assert!(
        mail.subject.ends_with("got 4,820 views"),
        "{}",
        mail.subject
    );
    let parts = [
        "4,820 views, and 41 comments",
        "Your next post",
        "Make this post",
    ];
    for part in parts {
        assert!(mail.text.contains(part), "{part} {}", mail.text);
    }
    assert!(mail.stop_link.is_some());
    let later = monday + Duration::minutes(10);
    assert_eq!(list_new_mails(&world, later).await, []);
    let next = monday + Duration::weeks(1);
    assert_eq!(list_new_mails(&world, next).await, []);
}
