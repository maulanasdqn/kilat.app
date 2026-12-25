#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use std::time::Duration;

use axum::http::{Method, StatusCode};
use common::account_world::PASSWORD;
use common::credit_world::{CreditWorld, EMAIL};
use serde_json::{json, Value};

const NEW_EMAIL: &str = "sam@new.example";
const PATH: &str = "/account/new-email";

fn list_bill_emails(world: &CreditWorld) -> Vec<String> {
    let emails = world.payments.bill_emails.lock();
    let emails = emails.expect("The fake payments stopped.");
    emails.values().cloned().collect()
}

async fn wait_for_bills(world: &CreditWorld) -> Vec<String> {
    for _ in 0..200 {
        let found = list_bill_emails(world);
        if !found.is_empty() {
            return found;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("The bills did not get the new email.");
}

#[tokio::test]
async fn move_login_and_bills() {
    let world = CreditWorld::build(1_000).await;
    let body = json!({ "plan": "starter" });
    let paid = world.posts.send((Method::POST, "/credits/checkout"), body);
    assert_eq!(paid.await.status, StatusCode::OK);
    let wish = json!({ "email": NEW_EMAIL, "password": PASSWORD });
    let sent = world.posts.send((Method::POST, PATH), wish).await;
    assert_eq!(sent.status, StatusCode::ACCEPTED, "{}", sent.json);
    assert_eq!(world.load("/account").await["email"], EMAIL);
    let token = world.posts.accounts.read_token(NEW_EMAIL);
    let call = (Method::POST, "/account/new-email/saved");
    let body = json!({ "token": token });
    let visitor = world.posts.accounts.send(call.clone(), None, body.clone());
    assert_eq!(visitor.await.status, StatusCode::UNAUTHORIZED);
    let saved = world.posts.send(call.clone(), body.clone()).await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.json);
    assert_eq!(saved.json["email"], NEW_EMAIL);
    assert_eq!(saved.json["is_confirmed"], true);
    assert_eq!(wait_for_bills(&world).await, [NEW_EMAIL]);
    let again = world.posts.send(call, body).await;
    assert_eq!(again.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn reject_wrong_password() {
    let world = CreditWorld::build(1_000).await;
    let wish = json!({ "email": NEW_EMAIL, "password": "wrong words" });
    let sent = world.posts.send((Method::POST, PATH), wish.clone()).await;
    assert_eq!(sent.status, StatusCode::BAD_REQUEST);
    let accounts = &world.posts.accounts;
    let visitor = accounts.send((Method::POST, PATH), None, wish).await;
    assert_eq!(visitor.status, StatusCode::UNAUTHORIZED);
    assert_eq!(visitor.json.get("email"), None::<&Value>);
}
