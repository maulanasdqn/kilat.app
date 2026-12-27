#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::post_world::PostWorld;
use common::weekly_world::{build_confirmed, run_monday, save_weekly};
use kilat_core::domain::post_port::PostFacts;
use serde_json::{json, Value};

const WAY: &str = "Message us on Instagram";
const PRICE: &str = "Knife sharpening from $8";
const TOLD: &str = "House Blend, fresh each Monday";

async fn load_brand(world: &PostWorld) -> Value {
    let brand = world.send((Method::GET, "/brand"), Value::Null);
    brand.await.json
}

async fn save_brand(world: &PostWorld, change: &dyn Fn(&mut Value)) -> (StatusCode, Value) {
    let mut brand = load_brand(world).await;
    brand.as_object_mut().unwrap().remove("countries");
    change(&mut brand);
    let answer = world.send((Method::PUT, "/brand"), brand).await;
    (answer.status, answer.json)
}

async fn save_facts(world: &PostWorld, others: Value) {
    let facts = json!({ "way_to_buy": WAY, "price": PRICE, "others": others });
    let (status, brand) = save_brand(world, &|brand| brand["facts"] = facts.clone()).await;
    assert_eq!(status, StatusCode::OK, "{brand}");
}

fn list_facts(world: &PostWorld) -> Vec<PostFacts> {
    let requests = world.writer.requests.lock().unwrap();
    requests
        .iter()
        .map(|request| request.facts.clone())
        .collect()
}

async fn write_post(world: &PostWorld, number: usize) -> PostFacts {
    let body = json!({ "idea": "Morning", "product_text": format!("{TOLD} {number}"),
        "image_key": format!("images/{}", "a".repeat(64)) });
    world.create_post(body).await;
    list_facts(world).pop().unwrap()
}

#[tokio::test]
async fn send_facts_of_brand() {
    let world = PostWorld::build().await;
    save_facts(&world, json!(["We come to you", "Ready in two days"])).await;
    let first = write_post(&world, 1).await;
    assert_eq!(first.facts_of_the_brand[0], PRICE);
    assert_eq!(first.way_to_buy.as_deref(), Some(WAY));
    assert!(first.build_text().contains("Ready in two days"));
    let second = write_post(&world, 2).await;
    assert_eq!(second.facts_of_the_brand[0], "We come to you");
    assert_eq!(second.way_to_buy, None);
}

#[tokio::test]
async fn hide_removed_facts() {
    let world = PostWorld::build().await;
    save_facts(&world, json!(["We come to you", "Our knives are cheap"])).await;
    let left_out = |brand: &mut Value| brand["left_out"] = json!(["cheap"]);
    assert_eq!(save_brand(&world, &left_out).await.0, StatusCode::OK);
    save_facts(&world, json!(["Our knives are cheap"])).await;
    let facts = write_post(&world, 1).await;
    assert_eq!(facts.facts_of_the_brand, [PRICE]);
}

#[tokio::test]
async fn write_without_facts() {
    let world = PostWorld::build().await;
    let facts = write_post(&world, 1).await;
    assert!(facts.facts_of_the_brand.is_empty());
    let sent = serde_json::to_value(&facts).unwrap();
    assert!(sent.get("facts_of_the_brand").is_none());
    assert!(sent.get("way_to_buy").is_none());
}

#[tokio::test]
async fn use_new_fact_weekly() {
    let world = build_confirmed().await;
    save_facts(&world, json!(["We come to you"])).await;
    let (status, view) = save_weekly(&world, (3, json!(["tiktok"]))).await;
    assert_eq!(status, StatusCode::OK, "{view}");
    run_monday(&world, 0).await;
    let facts = list_facts(&world);
    let firsts: Vec<&str> = facts
        .iter()
        .map(|facts| facts.facts_of_the_brand[0].as_str())
        .collect();
    assert!(firsts.contains(&PRICE) && firsts.contains(&"We come to you"));
    let ways = facts.iter().filter(|facts| facts.way_to_buy.is_some());
    assert!((1..facts.len()).contains(&ways.count()), "{facts:?}");
}

#[tokio::test]
async fn reject_eleven_facts() {
    let world = PostWorld::build().await;
    let others: Vec<String> = (0..11).map(|number| format!("Fact {number}")).collect();
    let facts = json!({ "others": others });
    let (status, answer) = save_brand(&world, &|brand| brand["facts"] = facts.clone()).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(answer["error"], "Write 10 facts at most.");
}

#[tokio::test]
async fn save_told_answers() {
    let world = PostWorld::build().await;
    let zone = json!({ "time_zone": "Europe/Berlin" });
    world.send((Method::PUT, "/plan/zone"), zone).await;
    let told = json!({ "name": "Mill Lane", "offer": "Knife sharpening for home cooks",
        "way_to_buy": WAY });
    let answer = world.send((Method::POST, "/brand/told"), told).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
    let brand = load_brand(&world).await;
    assert_eq!(brand["facts"]["way_to_buy"], WAY);
    assert_eq!(brand["buyers"], "Home cooks");
    let told = json!({ "name": "Mill Lane", "offer": "Knife sharpening" });
    world.send((Method::POST, "/brand/told"), told).await;
    assert_eq!(load_brand(&world).await["facts"]["way_to_buy"], WAY);
}

#[tokio::test]
async fn hold_promise_without_link() {
    const PROMISE: &str = "Our wax cures acne";
    let world = PostWorld::build().await;
    save_facts(&world, json!([PROMISE])).await;
    let brand = load_brand(&world).await;
    assert_eq!(brand["open_facts"], json!([PROMISE]));
    let facts = write_post(&world, 1).await;
    assert_eq!(facts.facts_of_the_brand, [PRICE]);
    let link = |link: &str| json!([{ "fact": PROMISE, "link": link }]);
    let wrong = |brand: &mut Value| brand["facts"]["links"] = link("my friend");
    assert_eq!(save_brand(&world, &wrong).await.0, StatusCode::BAD_REQUEST);
    let right = |brand: &mut Value| brand["facts"]["links"] = link("https://example.com/a");
    let (status, brand) = save_brand(&world, &right).await;
    assert_eq!((status, &brand["open_facts"]), (StatusCode::OK, &json!([])));
    let facts = write_post(&world, 2).await;
    assert!(facts.facts_of_the_brand.contains(&PROMISE.to_string()));
}

#[tokio::test]
async fn hold_typed_promise() {
    let world = PostWorld::build().await;
    save_facts(&world, json!(["Our wax cures acne"])).await;
    let body = json!({ "idea": "Morning", "product_text": TOLD,
        "image_key": format!("images/{}", "a".repeat(64)) });
    let post = world.create_post(body).await;
    let words =
        json!({ "first_line": "Fresh today", "text": "Our wax cures acne.", "last_line": "" });
    let path = format!("/posts/{}/words", post["id"].as_str().unwrap());
    let answer = world.send((Method::PUT, &path), words).await;
    let claims = answer.json["claims"].as_array().unwrap();
    let claim = claims
        .iter()
        .find(|row| row["sentence"] == "Our wax cures acne.");
    assert_eq!(claim.unwrap()["needs_link"], json!(true), "{}", answer.json);
}
