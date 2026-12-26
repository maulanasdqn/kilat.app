#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::post_world::PostWorld;
use serde_json::{json, Value};

const PATH: &str = "/account/help";

async fn send(world: &PostWorld, body: Value) -> StatusCode {
    world.send((Method::POST, PATH), body).await.status
}

#[tokio::test]
async fn send_words_with_post() {
    let world = PostWorld::build().await;
    let post = world.create_post(json!({ "idea": "Fresh beans" })).await;
    let body = json!({ "text": "It stopped two times.", "post_id": post["id"], "page": "/create" });
    assert_eq!(send(&world, body).await, StatusCode::NO_CONTENT);
    let mails = world.accounts.mailer.list_mails();
    let mail = mails.last().unwrap();
    assert_eq!(mail.to, "help@example.com");
    assert_eq!(mail.reply_to.as_deref(), Some("first@example.com"));
    assert!(mail.text.contains("It stopped two times."), "{}", mail.text);
    assert!(
        mail.text.contains("Post: Fresh beans, take"),
        "{}",
        mail.text
    );
    assert!(mail.text.contains("Page: /create"), "{}", mail.text);
    assert!(mail.text.contains("Device: Windows, Chrome"));
}

#[tokio::test]
async fn reject_empty_and_many() {
    let world = PostWorld::build().await;
    let strange = json!({ "text": "Help", "post_id": uuid::Uuid::new_v4() });
    assert_eq!(send(&world, strange).await, StatusCode::NO_CONTENT);
    let empty = json!({ "text": "  \n " });
    assert_eq!(send(&world, empty).await, StatusCode::BAD_REQUEST);
    for _ in 0..4 {
        let status = send(&world, json!({ "text": "Help" })).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
    }
    let last = send(&world, json!({ "text": "Help" })).await;
    assert_eq!(last, StatusCode::TOO_MANY_REQUESTS);
    let visitor = world
        .accounts
        .send((Method::POST, PATH), None, json!({ "text": "Help" }));
    assert_eq!(visitor.await.status, StatusCode::UNAUTHORIZED);
}
