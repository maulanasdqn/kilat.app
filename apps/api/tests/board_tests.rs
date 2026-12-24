#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use serde_json::{json, Value};
use uuid::Uuid;

use common::account_world::{AccountWorld, Answer};

const EMAIL: &str = "maya@example.com";

fn read_text(value: &Value) -> String {
    let text = value.as_str();
    text.expect("The answer has no text here.").to_string()
}

async fn save_ad(world: &AccountWorld, cookie: &str) -> Answer {
    let draft = json!({ "kind": "ad", "target_id": world.ad.id, "title": "Text of the client" });
    world
        .send((Method::POST, "/bookmarks"), Some(cookie), draft)
        .await
}

async fn send_empty(world: &AccountWorld, call: (Method, &str), cookie: &str) -> Answer {
    world.send(call, Some(cookie), Value::Null).await
}

async fn create_board(world: &AccountWorld, cookie: &str) -> (String, String) {
    let saved = save_ad(world, cookie).await;
    assert_eq!(saved.status, StatusCode::OK);
    let folder = read_text(&saved.json["folder"]["id"]);
    (folder, read_text(&saved.json["bookmark"]["id"]))
}

#[tokio::test]
async fn save_copies_catalog_ad() {
    let world = AccountWorld::build().await;
    let cookie = world.create_person_session(EMAIL).await;
    let (folder, bookmark) = create_board(&world, &cookie).await;
    let again = save_ad(&world, &cookie).await;
    assert_eq!(read_text(&again.json["folder"]["id"]), folder);
    assert_eq!(read_text(&again.json["bookmark"]["id"]), bookmark);
    let path = format!("/folders/{folder}");
    let board = send_empty(&world, (Method::GET, &path), &cookie).await.json;
    assert_eq!(board["folder"]["name"], "My ideas");
    assert_eq!(board["items"][0]["title"], "Fresh beans");
    assert_eq!(board["items"][0]["ad"]["brand"], "Harbor Roast");
    let saved = send_empty(&world, (Method::GET, "/bookmarks"), &cookie).await;
    assert_eq!(saved.json[0]["target_id"], json!(world.ad.id));
    let draft = json!({ "kind": "ad", "target_id": Uuid::new_v4(), "title": "Other" });
    let call = (Method::POST, "/bookmarks");
    let missing = world.send(call, Some(&cookie), draft).await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn save_restores_items() {
    let world = AccountWorld::build().await;
    let cookie = world.create_person_session(EMAIL).await;
    let (folder, bookmark) = create_board(&world, &cookie).await;
    let board = format!("/folders/{folder}");
    let item = format!("{board}/bookmarks/{bookmark}");
    let note = (Method::PUT, format!("{item}/note"));
    let draft = json!({ "note": " Show the roast date " });
    let noted = world.send((note.0, &note.1), Some(&cookie), draft).await;
    assert_eq!(noted.json["note"], "Show the roast date");
    for path in [&item, &board] {
        let deleted = send_empty(&world, (Method::DELETE, path), &cookie).await;
        assert_eq!(deleted.status, StatusCode::OK);
    }
    let gone = send_empty(&world, (Method::GET, &board), &cookie).await;
    assert_eq!(gone.status, StatusCode::NOT_FOUND);
    for path in [&board, &item] {
        let restore = format!("{path}/restore");
        let restored = send_empty(&world, (Method::POST, &restore), &cookie).await;
        assert_eq!(restored.status, StatusCode::OK);
    }
    let page = send_empty(&world, (Method::GET, &board), &cookie).await;
    assert_eq!(page.json["items"][0]["note"], "Show the roast date");
}

#[tokio::test]
async fn hide_boards_of_others() {
    let world = AccountWorld::build().await;
    let cookie = world.create_person_session(EMAIL).await;
    let other = world.create_person_session("other@example.com").await;
    let (folder, bookmark) = create_board(&world, &cookie).await;
    let board = format!("/folders/{folder}");
    let item = format!("{board}/bookmarks/{bookmark}");
    let share = format!("{board}/share");
    let restore = format!("{board}/restore");
    for call in [
        (Method::GET, &board),
        (Method::DELETE, &board),
        (Method::DELETE, &item),
        (Method::PUT, &share),
        (Method::DELETE, &share),
        (Method::POST, &restore),
    ] {
        let answer = send_empty(&world, (call.0, call.1), &other).await;
        assert_eq!(answer.status, StatusCode::NOT_FOUND, "{}", call.1);
    }
    let saved = send_empty(&world, (Method::GET, "/bookmarks"), &other).await;
    assert_eq!(saved.json, json!([]));
}
