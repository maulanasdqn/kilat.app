#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use std::sync::Arc;

use axum::http::Method;
use chrono::Duration;
use common::added_world::send_picture;
use common::post_world::PostWorld;
use common::weekly_world::{
    build_confirmed, load_json, run_monday, save_weekly, wait_for_mail, WEEKLY,
};
use kilat_core::adapter::memory::MemorySearchRepository;
use kilat_core::domain::search_port::SearchRepository;
use kilat_core::domain::source_search::{SearchOutcome, SearchState, SearchTopic, PERSON_PRIORITY};
use serde_json::{json, Value};
use uuid::Uuid;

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

async fn build_goods_world() -> PostWorld {
    let world = build_bare_world(build_app()).await;
    let mut brand = load_json(&world, "/brand").await;
    brand.as_object_mut().unwrap().remove("countries");
    brand["is_service"] = json!(false);
    brand["product_types"] = json!(["Coffee beans"]);
    let answer = world.send((Method::PUT, "/brand"), brand).await;
    assert!(answer.status.is_success(), "{}", answer.json);
    world
}

async fn save_old_read(world: &mut PostWorld, outcome: &SearchOutcome) {
    let searches = MemorySearchRepository::default();
    let catalog_id = world.accounts.catalog_id;
    let topic = SearchTopic::build("shopify", "tallyjar.example", None);
    let started = searches.try_start_search(catalog_id, (&topic, PERSON_PRIORITY));
    assert!(started.await.unwrap());
    let job_id = Uuid::new_v4();
    let saved = searches.save_search_job(catalog_id, (&topic, job_id));
    saved.await.unwrap();
    searches.save_outcome(job_id, outcome).await.unwrap();
    searches.move_back(Duration::hours(36));
    let state = Arc::get_mut(&mut world.accounts.state).unwrap();
    state.marketing.brand_state.searches = Arc::new(searches);
}

#[tokio::test]
async fn show_picture_after_day() {
    let failed = SearchOutcome {
        state: SearchState::Failed,
        ..SearchOutcome::build_found(0)
    };
    for outcome in [SearchOutcome::build_found(0), failed] {
        let mut world = build_goods_world().await;
        save_weekly(&world, (1, json!(["instagram"]))).await;
        save_old_read(&mut world, &outcome).await;
        run_monday(&world, 0).await;
        wait_for_mail(&world, "your posts wait for a picture").await;
        for _ in 0..2 {
            let page = load_json(&world, IDEAS).await;
            let shown = (&page["must_add_picture"], &page["is_reading"]);
            assert_eq!(shown, (&json!(true), &json!(false)), "{outcome:?}");
            assert!(!list_keys(&page).is_empty(), "{page}");
        }
    }
}

#[tokio::test]
async fn hide_picture_in_read() {
    let mut world = build_goods_world().await;
    let state = Arc::get_mut(&mut world.accounts.state).unwrap();
    state.marketing.brand_state.searches = Arc::new(MemorySearchRepository::default());
    let page = load_json(&world, IDEAS).await;
    let shown = (&page["must_add_picture"], &page["is_reading"]);
    assert_eq!(shown, (&json!(false), &json!(true)));
    assert!(list_keys(&page).is_empty(), "{page}");
}

#[tokio::test]
async fn show_told_brand() {
    let world = build_confirmed().await;
    let body = json!({ "name": "Candle Room", "offer": "Handmade soy candles" });
    let answer = world.send((Method::POST, "/brand/told"), body).await;
    assert!(answer.status.is_success(), "{}", answer.json);
    let page = load_json(&world, IDEAS).await;
    assert_eq!(page["ideas"][0]["reason"]["is_told"], true, "{page}");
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
