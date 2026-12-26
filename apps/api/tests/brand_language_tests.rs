#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::Method;
use common::post_world::PostWorld;
use serde_json::{json, Value};

async fn save_countries(world: &PostWorld, code: &str) -> Value {
    let body = json!({ "countries": [code] });
    let answer = world.send((Method::PUT, "/brand/countries"), body).await;
    json!([
        answer.json["language"],
        answer.json["wanted_language"]["name"]
    ])
}

async fn save_brand(world: &PostWorld, language: Option<&str>) -> Value {
    let brand = json!({
        "step": "done", "name": "Harbor", "offer": "Coffee", "product_types": ["Coffee beans"],
        "language": language
    });
    let answer = world.send((Method::PUT, "/brand"), brand).await;
    json!([
        answer.json["language"],
        answer.json["wanted_language"]["name"]
    ])
}

async fn find_written_language(world: &PostWorld) -> String {
    world.create_post(json!({ "idea": "Fresh" })).await;
    let requests = world.writer.requests.lock().unwrap();
    requests.last().unwrap().language.clone()
}

#[tokio::test]
async fn write_in_chosen_language() {
    let world = PostWorld::build().await;
    assert_eq!(save_countries(&world, "US").await, json!(["en", null]));
    assert_eq!(save_brand(&world, Some("es")).await, json!(["es", null]));
    assert_eq!(find_written_language(&world).await, "Spanish");
    assert_eq!(save_brand(&world, None).await, json!(["es", null]));
}

#[tokio::test]
async fn show_box_after_move() {
    let world = PostWorld::build().await;
    save_countries(&world, "US").await;
    save_brand(&world, Some("en")).await;
    assert_eq!(save_countries(&world, "DE").await, json!(["en", "German"]));
    assert_eq!(find_written_language(&world).await, "English");
    assert_eq!(
        save_brand(&world, Some("en")).await,
        json!(["en", "German"])
    );
    let path = (Method::PUT, "/brand/language");
    let same = world.send(path.clone(), json!({ "language": "en" })).await;
    assert_eq!(same.json["wanted_language"], Value::Null);
    assert_eq!(save_countries(&world, "FR").await, json!(["en", "French"]));
    let french = world.send(path.clone(), json!({ "language": "fr" })).await;
    assert_eq!(french.json["language"], "fr");
    assert_eq!(find_written_language(&world).await, "French");
    let unknown = world.send(path, json!({ "language": "xx" })).await;
    assert_eq!(unknown.status.as_u16(), 400);
}

#[tokio::test]
async fn use_country_during_setup() {
    let world = PostWorld::build().await;
    let told = json!({ "name": "Harbor", "offer": "Coffee beans" });
    let answer = world.send((Method::POST, "/brand/told"), told).await;
    assert_eq!(answer.json["language"], Value::Null);
    assert_eq!(save_countries(&world, "US").await, json!(["en", null]));
    assert_eq!(save_countries(&world, "DE").await, json!(["de", null]));
}
