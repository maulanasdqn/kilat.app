#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use chrono::{DateTime, Duration, Utc};
use common::post_world::PostWorld;
use kilat_api::http::marketing::post_letters::send_daily_mails;
use kilat_core::domain::mail_port::Mail;
use serde_json::{json, Value};

const EMAIL: &str = "first@example.com";

async fn create_draft(world: &PostWorld, first_line: &str) -> Value {
    let post = world.create_post(json!({ "idea": "Fresh beans" })).await;
    let words = json!({ "first_line": first_line, "text": "Ours do.", "last_line": "" });
    let path = format!("/posts/{}/words", post["id"].as_str().unwrap());
    world.send((Method::PUT, path.as_str()), words).await.json
}

async fn build_reader() -> PostWorld {
    let world = PostWorld::build().await;
    let accounts = &world.accounts;
    accounts.accept_email_link(EMAIL, &world.cookie).await;
    let answer = world.send((Method::GET, "/posts/waiting?time_zone=UTC"), Value::Null);
    assert_eq!(answer.await.status, StatusCode::OK);
    world
}

#[tokio::test]
async fn send_mail_without_home() {
    let world = PostWorld::build().await;
    world.accounts.accept_email_link(EMAIL, &world.cookie).await;
    let zone = (Method::POST, "/plan/zone");
    let read = async || {
        let answer = world.send((Method::GET, "/account"), Value::Null).await;
        answer.json["has_time_zone"].clone()
    };
    assert_eq!(read().await, json!(false));
    let wrong = world.send(zone.clone(), json!({ "time_zone": "Mars/Base" }));
    assert_eq!(wrong.await.status, StatusCode::BAD_REQUEST);
    for name in ["UTC", "Asia/Jakarta"] {
        let saved = world.send(zone.clone(), json!({ "time_zone": name }));
        assert_eq!(saved.await.status, StatusCode::NO_CONTENT);
    }
    assert_eq!(read().await, json!(true));
    create_draft(&world, "Fresh beans").await;
    let mails = list_new_mails(&world, build_morning(1)).await;
    assert_eq!(mails.len(), 1);
}

fn build_morning(days: i64) -> DateTime<Utc> {
    let day = (Utc::now() + Duration::days(days)).date_naive();
    day.and_hms_opt(8, 30, 0).unwrap().and_utc()
}

async fn list_new_mails(world: &PostWorld, now: DateTime<Utc>) -> Vec<Mail> {
    let count = world.accounts.mailer.list_mails().len();
    send_daily_mails(&world.accounts.state, now).await.unwrap();
    world.accounts.mailer.list_mails().split_off(count)
}

#[tokio::test]
async fn send_one_mail_daily() {
    let world = build_reader().await;
    let morning = build_morning(1);
    assert_eq!(list_new_mails(&world, morning).await, []);
    create_draft(&world, "Fresh beans").await;
    create_draft(&world, "Beans of today").await;
    let night = morning - Duration::hours(4) + Duration::days(1);
    assert_eq!(list_new_mails(&world, night).await, []);
    let next = morning + Duration::days(1);
    let mails = list_new_mails(&world, next).await;
    assert_eq!(mails.len(), 1);
    assert_eq!(mails[0].to, EMAIL);
    assert!(mails[0].subject.contains("“Fresh beans” and 1 more post"));
    assert_eq!(mails[0].text.matches("/create/posts/").count(), 2);
    create_draft(&world, "Beans of the week").await;
    let later = next + Duration::hours(1);
    assert_eq!(list_new_mails(&world, later).await, []);
}

#[tokio::test]
async fn hide_old_news() {
    let world = build_reader().await;
    create_draft(&world, "Fresh beans").await;
    assert_eq!(list_new_mails(&world, build_morning(1)).await.len(), 1);
    assert_eq!(list_new_mails(&world, build_morning(2)).await.len(), 0);
    create_draft(&world, "Beans of today").await;
    assert_eq!(list_new_mails(&world, build_morning(3)).await.len(), 1);
}

#[tokio::test]
async fn stop_mail_without_login() {
    let world = build_reader().await;
    create_draft(&world, "Fresh beans").await;
    let mails = list_new_mails(&world, build_morning(1)).await;
    let link = mails[0].stop_link.clone().unwrap();
    let (_, path) = link.split_once("/api/v1").unwrap();
    let send = async |path: String| {
        let accounts = &world.accounts;
        let call = (Method::POST, path.as_str());
        let status = accounts.send(call, None, Value::Null).await.status;
        let read = world.send((Method::GET, "/account/mails"), Value::Null);
        (status, read.await.json["stopped"].clone())
    };
    let (status, stopped) = send(path.to_string()).await;
    assert_eq!(
        (status, stopped),
        (StatusCode::NO_CONTENT, json!(["daily"]))
    );
    create_draft(&world, "Beans of today").await;
    assert_eq!(list_new_mails(&world, build_morning(3)).await, []);
    let (status, stopped) = send(path.replace("/stop", "/start")).await;
    assert_eq!((status, stopped), (StatusCode::NO_CONTENT, json!([])));
    let (status, _) = send("/mails/stop?kind=daily&key=wrong".to_string()).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let body = json!({ "kind": "due", "is_on": false });
    let choices = world.send((Method::PUT, "/account/mails"), body).await.json;
    assert_eq!(choices["stopped"], json!(["due"]));
}
