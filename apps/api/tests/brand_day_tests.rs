#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use chrono::{DateTime, Datelike, Timelike, Utc};
use chrono_tz::Tz;
use common::credit_world::CreditWorld;
use common::post_world::PostWorld;
use serde_json::{json, Value};

const BRANDS: &str = "/account/brands";
const CHOICE: &str = "/account/brands/choice";
const ZONES: [Tz; 2] = [Tz::Pacific__Kiritimati, Tz::Pacific__Midway];

async fn send(world: &PostWorld, call: (Method, &str), body: Value) -> Value {
    let answer = world.send(call, body).await;
    assert!(answer.status.is_success(), "{}", answer.json);
    answer.json
}

async fn save_zone(world: &PostWorld, zone: Tz) {
    let body = json!({ "time_zone": zone.name() });
    send(world, (Method::PUT, "/plan/zone"), body).await;
}

fn parse_moment(value: &Value) -> DateTime<Utc> {
    serde_json::from_value(value.clone()).unwrap()
}

#[tokio::test]
async fn start_month_in_zone() {
    for zone in ZONES {
        let world = PostWorld::build().await;
        save_zone(&world, zone).await;
        let page = send(&world, (Method::GET, "/plan/ideas"), Value::Null).await;
        let opens_at = parse_moment(&page["wait"]["opens_at"]);
        let local = opens_at.with_timezone(&zone);
        let shown = (local.day(), local.hour(), local.minute());
        assert_eq!(shown, (1, 0, 0), "{}", zone.name());
    }
}

#[tokio::test]
async fn show_day_in_zone() {
    for zone in ZONES {
        let world = CreditWorld::build(500).await;
        let posts = &world.posts;
        let pro = json!({ "plan": "pro", "is_today": true });
        send(posts, (Method::POST, "/credits/checkout"), pro).await;
        let first = world.load(BRANDS).await["brands"][0]["id"].clone();
        let created = posts.send((Method::POST, BRANDS), Value::Null).await;
        assert_eq!(created.status, StatusCode::CREATED);
        let path = format!("{BRANDS}/{}/open", first.as_str().unwrap());
        send(posts, (Method::POST, &path), Value::Null).await;
        save_zone(posts, zone).await;
        let next = world.load("/credits/move?plan=starter").await;
        send(posts, (Method::POST, "/credits/move"), next).await;
        let plan = world.load("/credits").await;
        let moment = parse_moment(&plan["subscription"]["next_bill_at"]);
        let day = moment.with_timezone(&zone).format("%B %-d").to_string();
        let page = world.load(CHOICE).await;
        assert_eq!(page["last_day"], day, "{}", zone.name());
    }
}
