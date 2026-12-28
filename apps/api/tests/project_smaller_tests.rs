#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::project_world::{read_text, ProjectWorld};
use serde_json::{json, Value};

async fn build_world() -> ProjectWorld {
    let mut world = ProjectWorld::build().await;
    let body = json!({ "name": "Website", "short_name": "WEB", "template": "development" });
    let created = world.send((Method::POST, "/projects"), body).await;
    world.project = created.json;
    world
}

fn build_smaller(world: &ProjectWorld, (title, main): (&str, &Value)) -> Value {
    json!({ "title": title, "status_id": world.get_status(0), "main_id": main["id"] })
}

async fn add_smaller(world: &ProjectWorld, pair: (&str, &Value)) -> Value {
    let body = build_smaller(world, pair);
    world.run(Method::POST, ("/cards", body)).await
}

#[tokio::test]
async fn add_smaller_one_level() {
    let world = build_world().await;
    let main = world.add_card("Open the page", 1).await;
    let small = add_smaller(&world, ("Take the pictures", &main)).await;
    assert_eq!(small["main_id"], main["id"]);
    assert_eq!(small["number"], 2);
    let body = build_smaller(&world, ("Too deep", &small));
    let deep = world.try_run(Method::POST, ("/cards", body)).await;
    assert_eq!(deep.status, StatusCode::BAD_REQUEST);
    let lost = json!({ "id": uuid::Uuid::new_v4() });
    let body = build_smaller(&world, ("Lost", &lost));
    let lost = world.try_run(Method::POST, ("/cards", body)).await;
    assert_eq!(lost.status, StatusCode::NOT_FOUND);
    let path = format!("/cards/{}", read_text(&small["id"]));
    let body = json!({ "title": "Take two pictures", "main_id": null });
    world.run(Method::PUT, (&path, body)).await;
    let small = world.run(Method::GET, (&path, Value::Null)).await;
    assert_eq!(small["title"], "Take two pictures");
    assert_eq!(small["main_id"], main["id"]);
}

#[tokio::test]
async fn hold_fifty_smaller_issues() {
    let world = build_world().await;
    let main = world.add_card("Open the page", 1).await;
    for number in 0..50 {
        add_smaller(&world, (&format!("Step {number}"), &main)).await;
    }
    let body = build_smaller(&world, ("One more", &main));
    let more = world.try_run(Method::POST, ("/cards", body)).await;
    assert_eq!(more.status, StatusCode::BAD_REQUEST);
    let projects = world.send((Method::GET, "/projects"), Value::Null).await;
    assert_eq!(projects.json[0]["open_count"], 1);
}

#[tokio::test]
async fn delete_main_with_smaller() {
    let world = build_world().await;
    let main = world.add_card("Open the page", 1).await;
    let small = add_smaller(&world, ("Take the pictures", &main)).await;
    let path = format!("/cards/{}", read_text(&small["id"]));
    let body = json!({ "status_id": world.get_status(4), "place": 0 });
    let place = format!("{path}/place");
    let done = world.run(Method::PUT, (&place, body)).await;
    assert_eq!(done["old_status_id"], small["status_id"]);
    let main_path = format!("/cards/{}", read_text(&main["id"]));
    let open = world.run(Method::GET, (&main_path, Value::Null)).await;
    assert_eq!(open["status_id"], main["status_id"]);
    world.run(Method::DELETE, (&main_path, Value::Null)).await;
    let lost = world.try_run(Method::GET, (&path, Value::Null)).await;
    assert_eq!(lost.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn reject_smaller_of_company() {
    let world = ProjectWorld::build().await;
    let main = world.add_card("Green Bean Cafe", 1).await;
    let body = build_smaller(&world, ("Call them", &main));
    let refused = world.try_run(Method::POST, ("/cards", body)).await;
    assert_eq!(refused.status, StatusCode::BAD_REQUEST);
}
