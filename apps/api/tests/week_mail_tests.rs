#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use chrono::{DateTime, Datelike, Duration, Utc, Weekday};
use common::post_world::PostWorld;
use kilat_api::http::marketing::week_mails::send_week_mails;
use kilat_core::domain::mail_port::Mail;
use kilat_core::domain::marketing::{Ad, AdDraft};
use serde_json::{json, Value};

const EMAIL: &str = "first@example.com";

fn find_next_monday(weeks: i64) -> DateTime<Utc> {
    let mut day = Utc::now().date_naive() + Duration::days(1);
    while day.weekday() != Weekday::Mon {
        day += Duration::days(1);
    }
    let day = day + Duration::weeks(weeks);
    day.and_hms_opt(8, 30, 0).unwrap().and_utc()
}

async fn save_ad(world: &PostWorld, number: i64) -> Ad {
    let draft: AdDraft = serde_json::from_value(json!({
        "source": "meta_ads", "source_url": format!("https://ads.example/new/{number}"),
        "title": format!("Coffee for {number}"), "brand": "Harbor Roast",
        "body": format!("Whole beans, bag {number}"), "started_at": Utc::now() - Duration::days(1),
    }))
    .unwrap();
    let accounts = &world.accounts;
    let ads = &accounts.state.marketing.repository;
    ads.save_ad(accounts.ad.tenant_id, &draft).await.unwrap()
}

async fn build_reader() -> PostWorld {
    let world = PostWorld::build().await;
    let accounts = &world.accounts;
    accounts.accept_email_link(EMAIL, &world.cookie).await;
    let zone = world.send((Method::GET, "/posts/waiting?time_zone=UTC"), Value::Null);
    assert_eq!(zone.await.status, StatusCode::OK);
    let follow = json!({ "brand": "Harbor Roast" });
    let followed = world.send((Method::POST, "/brands/followed"), follow).await;
    assert_eq!(followed.status, StatusCode::NO_CONTENT);
    world
}

async fn list_new_mails(world: &PostWorld, now: DateTime<Utc>) -> Vec<Mail> {
    let count = world.accounts.mailer.list_mails().len();
    send_week_mails(&world.accounts.state, now).await.unwrap();
    world.accounts.mailer.list_mails().split_off(count)
}

#[tokio::test]
async fn send_changes_on_monday() {
    let world = build_reader().await;
    let monday = find_next_monday(0);
    for number in 1..=3 {
        save_ad(&world, number).await;
    }
    for hours in [-24, -2, 24] {
        let other = monday + Duration::hours(hours);
        assert_eq!(list_new_mails(&world, other).await, [], "{hours}");
    }
    let mails = list_new_mails(&world, monday).await;
    assert_eq!((mails.len(), mails[0].to.as_str()), (1, EMAIL));
    let week = world.send((Method::GET, "/brand/week"), Value::Null).await;
    let count = &week.json["brands"]["rows"][0]["ad_count"];
    let subject = format!("Harbor Roast started {count} ads this week");
    assert!(mails[0].subject.ends_with(&subject), "{}", mails[0].subject);
    let brands = world.send((Method::GET, "/account/brands"), Value::Null);
    let brands = brands.await.json;
    let id = brands["brands"][0]["id"].as_str().unwrap();
    let link = format!("/open/{id}?to=/create/ad/");
    assert!(mails[0].text.contains(&link), "{}", mails[0].text);
    let later = monday + Duration::minutes(10);
    assert_eq!(list_new_mails(&world, later).await, []);
    assert_eq!(list_new_mails(&world, find_next_monday(1)).await, []);
}

#[tokio::test]
async fn send_nothing_without_changes() {
    let world = build_reader().await;
    assert_eq!(list_new_mails(&world, find_next_monday(0)).await, []);
}

#[tokio::test]
async fn stop_weekly_mail() {
    let world = build_reader().await;
    save_ad(&world, 1).await;
    let mails = list_new_mails(&world, find_next_monday(0)).await;
    let link = mails[0].stop_link.clone().unwrap();
    let (_, path) = link.split_once("/api/v1").unwrap();
    let call = (Method::POST, path);
    let stopped = world.accounts.send(call, None, Value::Null).await;
    assert_eq!(stopped.status, StatusCode::NO_CONTENT);
    let read = world.send((Method::GET, "/account/mails"), Value::Null);
    assert_eq!(read.await.json["stopped"], json!(["weekly"]));
    save_ad(&world, 2).await;
    assert_eq!(list_new_mails(&world, find_next_monday(1)).await, []);
}
