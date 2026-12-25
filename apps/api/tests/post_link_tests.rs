#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::post_world::PostWorld;
use serde_json::{json, Value};

const EMAIL: &str = "first@example.com";

async fn create_ready(world: &PostWorld) -> String {
    let post = world.create_post(json!({ "idea": "Fresh beans" })).await;
    let id = post["id"].as_str().unwrap().to_string();
    let words = json!({ "first_line": "Fresh beans", "text": "Ours do.", "last_line": "" });
    let path = format!("/posts/{id}/words");
    world.send((Method::PUT, path.as_str()), words).await;
    id
}

async fn save_plan(world: &PostWorld, id: &str) {
    let body = json!({ "places": ["instagram"], "time": { "kind": "hour" }, "time_zone": "UTC" });
    let path = format!("/posts/{id}/plan");
    let planned = world.send((Method::POST, path.as_str()), body).await;
    assert_eq!(planned.status, StatusCode::OK);
}

async fn send_link(world: &PostWorld, id: &str) -> StatusCode {
    let path = format!("/posts/{id}/mail");
    let answer = world.send((Method::POST, path.as_str()), Value::Null).await;
    answer.status
}

#[tokio::test]
async fn send_link_of_post() {
    let world = PostWorld::build().await;
    let mailer = &world.accounts.mailer;
    let id = create_ready(&world).await;
    save_plan(&world, &id).await;
    assert_eq!(send_link(&world, &id).await, StatusCode::BAD_REQUEST);
    world.accounts.accept_email_link(EMAIL, &world.cookie).await;
    let count = mailer.list_mails().len();
    for _ in 0..5 {
        assert_eq!(send_link(&world, &id).await, StatusCode::NO_CONTENT);
    }
    let status = send_link(&world, &id).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    let mails = mailer.list_mails().split_off(count);
    assert_eq!(mails.len(), 5);
    assert_eq!(mails[0].to, EMAIL);
    assert!(mails[0].text.contains(&id), "{}", mails[0].text);
}

#[tokio::test]
async fn reject_link_without_plan() {
    let world = PostWorld::build().await;
    world.accounts.accept_email_link(EMAIL, &world.cookie).await;
    let id = create_ready(&world).await;
    let count = world.accounts.mailer.list_mails().len();
    assert_eq!(send_link(&world, &id).await, StatusCode::BAD_REQUEST);
    let other = uuid::Uuid::new_v4().to_string();
    assert_eq!(send_link(&world, &other).await, StatusCode::NOT_FOUND);
    let body = json!({ "kind": "due", "is_on": false });
    world.send((Method::PUT, "/account/mails"), body).await;
    save_plan(&world, &id).await;
    assert_eq!(send_link(&world, &id).await, StatusCode::BAD_REQUEST);
    assert_eq!(world.accounts.mailer.list_mails().len(), count);
}
