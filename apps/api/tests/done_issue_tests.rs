#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::Method;
use chrono::Utc;
use common::project_world::{read_text, ProjectWorld};
use serde_json::{json, Value};

const WORK: &str = "/projects/work?time_zone=UTC";

async fn load_cards(world: &ProjectWorld) -> Vec<Value> {
    let work = world.send((Method::GET, WORK), Value::Null).await;
    work.json["cards"].as_array().unwrap().clone()
}

async fn add_due(world: &ProjectWorld) -> Value {
    let today = Utc::now().date_naive().to_string();
    let body = json!({ "title": "Fix the menu", "status_id": world.get_status(1), "day": today });
    world.run(Method::POST, ("/cards", body)).await
}

async fn move_to(world: &ProjectWorld, card: &Value, status: &Value) -> Value {
    let id = &card["id"];
    let body = json!({ "card_id": id, "status_id": status, "place": 0 });
    let end = format!("/cards/{}/place", read_text(id));
    world.run(Method::PUT, (&end, body)).await
}

#[tokio::test]
async fn close_due_issue() {
    let mut world = ProjectWorld::build().await;
    let body = json!({ "name": "Website", "short_name": "web", "template": "development" });
    world.project = world.send((Method::POST, "/projects"), body).await.json;
    add_due(&world).await;
    let due = load_cards(&world).await.remove(0);
    let statuses = world.project["statuses"].as_array().unwrap().clone();
    let done = statuses
        .iter()
        .find(|status| status["status_type"] == "done");
    assert_eq!(due["done_status_id"], done.unwrap()["id"]);
    let moved = move_to(&world, &due, &due["done_status_id"]).await;
    assert_eq!(moved["status_id"], due["done_status_id"]);
    assert_eq!(load_cards(&world).await, Vec::<Value>::new());
    let back = move_to(&world, &due, &due["status_id"]).await;
    assert_eq!(back["status_id"], world.get_status(1));
    assert_eq!(load_cards(&world).await, [due]);
}

#[tokio::test]
async fn hold_sales_open() {
    let world = ProjectWorld::build().await;
    add_due(&world).await;
    assert_eq!(load_cards(&world).await[0]["done_status_id"], Value::Null);
}
