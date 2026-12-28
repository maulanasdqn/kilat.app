use std::time::Duration as WaitTime;

use axum::http::{Method, StatusCode};
use chrono::{DateTime, Duration, Utc};
use chrono_tz::Tz;
use kilat_api::http::marketing::weekly::turns::start_weekly_posts;
use kilat_core::domain::weekly_posts::{find_next_monday, FIRST_HOUR};
use serde_json::{json, Value};

use super::post_world::PostWorld;

const EMAIL: &str = "first@example.com";
pub const WEEKLY: &str = "/plan/weekly";

pub fn find_monday(weeks: i64) -> DateTime<Utc> {
    let day = find_next_monday(Tz::UTC, Utc::now()) + Duration::weeks(weeks);
    day.and_hms_opt(FIRST_HOUR, 0, 0).unwrap().and_utc()
}

pub async fn build_confirmed() -> PostWorld {
    let world = PostWorld::build().await;
    let accounts = &world.accounts;
    accounts.accept_email_link(EMAIL, &world.cookie).await;
    world
}

pub async fn save_weekly(
    world: &PostWorld,
    (count, places): (usize, Value),
) -> (StatusCode, Value) {
    let body = json!({ "count": count, "places": places, "time_zone": "UTC" });
    let answer = world.send((Method::PUT, WEEKLY), body).await;
    (answer.status, answer.json)
}

pub async fn load_json(world: &PostWorld, path: &str) -> Value {
    let answer = world.send((Method::GET, path), Value::Null).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
    answer.json
}

pub async fn run_monday(world: &PostWorld, weeks: i64) -> Value {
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

pub async fn wait_for_mail(world: &PostWorld, words: &str) -> String {
    for _ in 0..400 {
        let mails = world.accounts.mailer.list_mails();
        if let Some(mail) = mails.iter().find(|mail| mail.subject.contains(words)) {
            return format!("{}\n{}", mail.subject, mail.text);
        }
        tokio::time::sleep(WaitTime::from_millis(5)).await;
    }
    panic!("No email came.");
}
