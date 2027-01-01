#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::post_world::PostWorld;
use serde_json::{json, Value};

#[tokio::test]
async fn save_countries_of_shop() {
    let world = PostWorld::build().await;
    let site = json!({ "script": {
        "name": "Tally Jar", "description": "A private budget app", "language": "en",
        "country": "US", "shipCountries": ["US", "DE", "XX"], "texts": [], "products": [],
    }});
    let jobs = &world.accounts.jobs;
    *jobs.extracted.lock().unwrap() = Some(site);
    let address = json!({ "address": "tallyjar.example" });
    let answer = world.send((Method::POST, "/brand/site"), address).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
    assert_eq!(answer.json["ship_countries"], json!(["US", "DE"]));
    *jobs.extracted.lock().unwrap() = None;
    let told = json!({ "name": "Tally Jar", "offer": "Budget apps" });
    world.send((Method::POST, "/brand/told"), told).await;
    let brand = world.send((Method::GET, "/brand"), Value::Null).await;
    assert_eq!(brand.json["ship_countries"], json!([]));
}
