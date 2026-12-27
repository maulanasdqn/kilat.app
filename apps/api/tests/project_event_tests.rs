#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::project_world::{read_text, ProjectWorld};
use serde_json::{json, Value};

#[tokio::test]
async fn write_notes_and_history() {
    let world = ProjectWorld::build().await;
    let card = world.add_card("Harbor Roast", 1).await;
    let end = format!("/cards/{}", read_text(&card["id"]));
    let events = format!("{end}/events");
    let same = json!({ "value": 360_000 });
    world.run(Method::PUT, (&end, same)).await;
    let changed = json!({ "value": 400_000, "contact": "The owner" });
    world.run(Method::PUT, (&end, changed)).await;
    for place in [0, 1] {
        let turn = json!({ "status_id": world.get_status(2), "place": place });
        world
            .run(Method::PUT, (&format!("{end}/place"), turn))
            .await;
    }
    let note = json!({ "text": " They want a sample " });
    let note = world.run(Method::POST, (&events, note)).await;
    let empty = world.try_run(Method::POST, (&events, json!({ "text": " " })));
    assert_eq!(empty.await.status, StatusCode::BAD_REQUEST);
    let list = world.run(Method::GET, (&events, Value::Null)).await;
    let kinds: Vec<&str> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|row| read_text(&row["kind"]))
        .collect();
    assert_eq!(kinds, ["added", "changed", "moved", "note"]);
    assert_eq!(list[1]["fields"], json!(["contact", "value"]));
    assert_eq!(list[2]["from"], "Emailed");
    assert_eq!(list[2]["to"], "Replied");
    assert_eq!(note["text"], "They want a sample");
    let step = format!("{events}/{}", read_text(&list[1]["id"]));
    let answer = world.try_run(Method::DELETE, (&step, Value::Null)).await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
    let own = format!("{events}/{}", read_text(&note["id"]));
    world.run(Method::DELETE, (&own, Value::Null)).await;
    let list = world.run(Method::GET, (&events, Value::Null)).await;
    assert_eq!(list.as_array().unwrap().len(), 3);
}
