#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::Method;
use common::added_world::send_picture;
use common::post_world::PostWorld;
use common::weekly_world::{
    build_confirmed, load_json, run_monday, save_weekly, wait_for_mail, WEEKLY,
};
use serde_json::{json, Value};

const IDEAS: &str = "/plan/ideas";

async fn build_bare_world(details: Value) -> PostWorld {
    let world = build_confirmed().await;
    let site = json!({ "script": {
        "name": details["name"], "description": details["offer"], "language": "en",
        "texts": [], "products": [], "pictures": [],
    }});
    let jobs = &world.accounts.jobs;
    *jobs.extracted.lock().unwrap() = Some(site);
    let address = json!({ "address": "tallyjar.example" });
    let answer = world.send((Method::POST, "/brand/site"), address).await;
    assert!(answer.status.is_success(), "{}", answer.json);
    *jobs.extracted.lock().unwrap() = None;
    world
}

fn build_app() -> Value {
    json!({ "name": "Tally Jar", "offer": "A private budget app" })
}

fn list_keys(page: &Value) -> Vec<&str> {
    let ideas = page["ideas"].as_array().unwrap().iter();
    ideas.map(|idea| idea["key"].as_str().unwrap()).collect()
}

async fn add_picture(world: &PostWorld) {
    send_picture(world, (Method::POST, "/posts/pictures"), "team").await;
}

#[tokio::test]
async fn show_ideas_without_picture() {
    let world = build_bare_world(build_app()).await;
    let bare = load_json(&world, IDEAS).await;
    assert_eq!(bare["must_add_picture"], true);
    assert!(!list_keys(&bare).is_empty(), "{bare}");
    assert_eq!(bare["ideas"][0]["product"], Value::Null);
    add_picture(&world).await;
    let page = load_json(&world, IDEAS).await;
    assert_eq!(page["must_add_picture"], false);
    assert_eq!(list_keys(&page), list_keys(&bare));
    let product = &page["ideas"][0]["product"];
    assert!(product["image_key"].is_string(), "{product}");
}

#[tokio::test]
async fn show_ideas_of_name() {
    let world = build_bare_world(json!({ "name": "Tally Jar", "offer": "" })).await;
    let bare = load_json(&world, IDEAS).await;
    assert_eq!(bare["must_add_picture"], true);
    add_picture(&world).await;
    let page = load_json(&world, IDEAS).await;
    assert_eq!(page["must_add_picture"], false);
    assert_eq!(list_keys(&page), list_keys(&bare));
}

#[tokio::test]
async fn send_way_to_picture() {
    let world = build_bare_world(build_app()).await;
    save_weekly(&world, (1, json!(["instagram"]))).await;
    let weekly = load_json(&world, WEEKLY).await;
    assert_eq!(weekly["must_add_picture"], true);
    assert_eq!(weekly["can_follow"], true);
    assert!(weekly["ideas"].as_u64().unwrap() > 0);
    run_monday(&world, 0).await;
    let last = load_json(&world, WEEKLY).await["last"].clone();
    assert_eq!(
        (&last["made"], &last["reason"]),
        (&json!(0), &json!("picture"))
    );
    let mail = wait_for_mail(&world, "your posts wait for a picture").await;
    assert!(mail.contains("Add a picture:"), "{mail}");
    assert!(mail.contains("?to=/publish/ideas"));
    assert!(!mail.contains("Follow"), "{mail}");
    add_picture(&world).await;
    let batch = run_monday(&world, 1).await;
    assert_eq!(batch["rows"][0]["state"], "ready", "{batch}");
}

#[tokio::test]
async fn count_follow_room() {
    let world = build_confirmed().await;
    assert_eq!(load_json(&world, WEEKLY).await["can_follow"], true);
    for number in 0..60 {
        let follow = json!({ "brand": format!("Brand {number}") });
        let answer = world.send((Method::POST, "/brands/followed"), follow).await;
        if !answer.status.is_success() {
            assert_eq!(load_json(&world, WEEKLY).await["can_follow"], false);
            return;
        }
    }
    panic!("A person can follow each brand.");
}
