#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::Method;
use chrono::{Duration, Utc};
use common::credit_world::{CreditWorld, PLAN};
use kilat_api::http::marketing::post_letters::send_daily_mails;
use kilat_api::http::marketing::trial_mails::send_trial_mails;
use kilat_core::domain::brand_profile::BrandDetails;
use kilat_core::domain::mail_port::Mail;
use kilat_core::domain::marketing::{Ad, AdDraft};
use kilat_core::domain::post::Post;
use serde_json::json;

async fn start_world() -> CreditWorld {
    let world = CreditWorld::build(500).await;
    world.accept_email().await;
    world.load(PLAN).await;
    world
}

async fn send_mails(world: &CreditWorld, days: &[i64]) -> Vec<Mail> {
    let accounts = &world.posts.accounts;
    let count = accounts.mailer.list_mails().len();
    for day in days {
        let now = Utc::now() + Duration::days(*day);
        send_trial_mails(&accounts.state, now).await.unwrap();
    }
    accounts.mailer.list_mails().split_off(count)
}

#[tokio::test]
async fn send_one_trial_mail() {
    let world = start_world().await;
    let body = json!({ "idea": "Fresh beans" });
    world.posts.create_post(body).await;
    assert_eq!(send_mails(&world, &[1, 9]).await.len(), 0);
    let mails = send_mails(&world, &[11, 11, 12]).await;
    assert_eq!(mails.len(), 1);
    assert!(mails[0].subject.contains("your trial ends on"));
    let text = &mails[0].text;
    assert!(text.starts_with("You made 1 post with kilat\n"), "{text}");
    assert!(text.contains("the first bill comes on"), "{text}");
    assert!(text.contains("kind=trial"), "{text}");
}

#[tokio::test]
async fn stop_mail_with_plan() {
    let world = start_world().await;
    let body = json!({ "plan": "starter" });
    let paid = world.posts.send((Method::POST, "/credits/checkout"), body);
    assert!(paid.await.status.is_success());
    assert_eq!(send_mails(&world, &[11]).await.len(), 0);
}

#[tokio::test]
async fn stop_trial_mail() {
    let world = start_world().await;
    let body = json!({ "kind": "trial", "is_on": false });
    let saved = world.posts.send((Method::PUT, "/account/mails"), body);
    assert_eq!(saved.await.json["stopped"], json!(["trial"]));
    assert_eq!(send_mails(&world, &[11]).await.len(), 0);
}

async fn save_ad(world: &CreditWorld, days: i64) -> Ad {
    let draft: AdDraft = serde_json::from_value(json!({
        "source": "meta_ads", "source_url": format!("https://ads.example/long/{days}"),
        "title": format!("Coffee for {days}"), "brand": "Harbor Roast",
        "body": format!("Whole beans, bag {days}"), "started_at": Utc::now() - Duration::days(days),
    }))
    .unwrap();
    let accounts = &world.posts.accounts;
    let ads = &accounts.state.marketing.repository;
    ads.save_ad(accounts.ad.tenant_id, &draft).await.unwrap()
}

#[tokio::test]
async fn send_first_ad() {
    let world = start_world().await;
    save_ad(&world, 3).await;
    let ad = save_ad(&world, 94).await;
    let name = json!({ "step": "done", "name": "Northbeam", "offer": "Coffee",
        "product_types": ["Coffee"] });
    let saved = world.posts.send((Method::PUT, "/brand"), name).await;
    assert!(saved.status.is_success(), "{}", saved.json);
    let follow = json!({ "brand": "Harbor Roast" });
    let followed = world.posts.send((Method::POST, "/brands/followed"), follow);
    assert!(followed.await.status.is_success());
    let mails = send_mails(&world, &[1, 1]).await;
    assert_eq!(mails.len(), 1);
    assert_eq!(mails[0].subject, "Northbeam: start from an ad that lasts");
    let link = format!("?to=/create/ad/{}", ad.id);
    assert!(mails[0].text.contains(&link), "{}", mails[0].text);
}

#[tokio::test]
async fn send_first_start() {
    let world = start_world().await;
    let brands = &world.posts.accounts.state.marketing.brands;
    let id = world.find_workspace();
    let details = BrandDetails::default();
    brands.save_details(id, &details).await.unwrap();
    let mails = send_mails(&world, &[0, 1, 2]).await;
    assert_eq!(mails.len(), 1);
    assert_eq!(mails[0].subject, "See three ads that fit your brand");
}

#[tokio::test]
async fn stop_first_without_ad() {
    let world = start_world().await;
    assert_eq!(send_mails(&world, &[1]).await.len(), 0);
}

#[tokio::test]
async fn stop_first_with_post() {
    let world = start_world().await;
    world.posts.create_post(json!({ "idea": "Beans" })).await;
    assert_eq!(send_mails(&world, &[1]).await.len(), 0);
}

#[tokio::test]
async fn send_one_end() {
    let world = start_world().await;
    world.posts.create_post(json!({ "idea": "Beans" })).await;
    let mails = send_mails(&world, &[13, 14, 15, 16, 30]).await;
    assert_eq!(mails.len(), 1);
    assert!(mails[0].subject.ends_with("our post is still here"));
    assert!(mails[0].text.contains("See my post:"), "{}", mails[0].text);
}

#[tokio::test]
async fn send_end_without_daily() {
    let world = start_world().await;
    world.posts.create_post(json!({ "idea": "Beans" })).await;
    let zone = json!({ "time_zone": "UTC" });
    let saved = world.posts.send((Method::POST, "/plan/zone"), zone).await;
    assert!(saved.status.is_success());
    let accounts = &world.posts.accounts;
    let end = (Utc::now() + Duration::days(15)).date_naive();
    let posts = accounts.state.marketing.posts.find_service().unwrap();
    let posts = &posts.posts;
    for post in posts.list_posts(world.find_workspace()).await.unwrap() {
        let created_at = Utc::now() + Duration::days(13);
        posts.save_post(&Post { created_at, ..post }).await.unwrap();
    }
    let mut found = Vec::new();
    for day in 0..2 {
        let morning = end.and_hms_opt(8, 30, 0).unwrap().and_utc() + Duration::days(day);
        let count = accounts.mailer.list_mails().len();
        for hour in 0..2 {
            let now = morning + Duration::hours(hour);
            send_daily_mails(&accounts.state, now).await.unwrap();
            send_trial_mails(&accounts.state, now).await.unwrap();
        }
        found.push(accounts.mailer.list_mails().split_off(count));
    }
    assert_eq!((found[0].len(), found[1].len()), (1, 1));
    assert!(found[0][0].subject.ends_with("our post is still here"));
    assert!(!found[1][0].text.contains("kind=trial"));
}

#[tokio::test]
async fn stop_end_without_post() {
    let world = start_world().await;
    assert_eq!(send_mails(&world, &[14, 15]).await.len(), 0);
}

#[tokio::test]
async fn stop_end_with_plan() {
    let world = start_world().await;
    world.posts.create_post(json!({ "idea": "Beans" })).await;
    let body = json!({ "plan": "starter" });
    let paid = world.posts.send((Method::POST, "/credits/checkout"), body);
    assert!(paid.await.status.is_success());
    assert_eq!(send_mails(&world, &[14, 15]).await.len(), 0);
}
