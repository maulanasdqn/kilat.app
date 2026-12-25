#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::Method;
use chrono::{Duration, Utc};
use common::credit_world::{CreditWorld, PLAN};
use kilat_api::http::marketing::trial_mails::send_trial_mails;
use kilat_core::domain::mail_port::Mail;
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
