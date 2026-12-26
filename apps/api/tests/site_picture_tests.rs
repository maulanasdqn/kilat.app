#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::post_world::PostWorld;
use serde_json::{json, Value};

const OFFER: &str = "Tally Jar, a private budget app for iPhone";
const LOST: &str = "We could not get this picture. Choose another one.";

async fn build_site_world(pictures: Value) -> PostWorld {
    let world = PostWorld::build().await;
    let site = json!({ "script": {
        "name": "Tally Jar", "description": "A private budget app for iPhone", "language": "en",
        "texts": [], "products": [], "pictures": pictures,
    }});
    let jobs = &world.accounts.jobs;
    *jobs.extracted.lock().unwrap() = Some(site);
    let address = json!({ "address": "tallyjar.example" });
    let answer = world.send((Method::POST, "/brand/site"), address).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
    *jobs.extracted.lock().unwrap() = None;
    world
}

async fn load_subject(world: &PostWorld) -> Value {
    let own = world.send((Method::GET, "/posts/products"), Value::Null);
    own.await.json["subject"].clone()
}

fn build_body(picture: &Value) -> Value {
    json!({ "idea": "Scan a receipt", "product_text": OFFER, "image_key": picture["image_key"] })
}

#[tokio::test]
async fn write_with_site_picture() {
    let links = json!([
        "https://cdn.example/a.jpg",
        "http://10.0.0.7/b.jpg",
        "https://cdn.example/c.jpg"
    ]);
    let world = build_site_world(links).await;
    let subject = load_subject(&world).await;
    assert_eq!(subject["website"], "tallyjar.example");
    assert_eq!(subject["pictures"], json!([]));
    let shown = subject["site_pictures"].as_array().unwrap();
    assert_eq!(shown.len(), 2);
    assert_eq!(shown[1]["image_url"], "https://cdn.example/c.jpg");
    let body = build_body(&shown[1]);
    let answer = world.send((Method::POST, "/posts"), body).await;
    assert_eq!(answer.status, StatusCode::CREATED, "{}", answer.json);
    let key = shown[1]["image_key"].as_str().unwrap();
    assert_eq!(answer.json["product"]["image_key"], key);
    let media = &world.accounts.state.marketing.media;
    let saved = media.find_object(key).await.unwrap().unwrap();
    assert_eq!(saved.content_type, "image/png");
    let first = shown[0]["image_key"].as_str().unwrap();
    assert!(media.find_object(first).await.unwrap().is_none());
    let subject = load_subject(&world).await;
    assert_eq!(subject["pictures"], json!([]));
    let choices = subject["choices"].as_array().unwrap();
    assert_eq!(choices.last().unwrap()["image_key"], key);
    assert_eq!(choices[0]["image_key"], first);
}

#[tokio::test]
async fn reject_lost_site_picture() {
    let world = build_site_world(json!(["https://cdn.example/lost.jpg"])).await;
    let before = world.send((Method::GET, "/posts/allowance"), Value::Null);
    let before = before.await.json;
    let subject = load_subject(&world).await;
    let body = build_body(&subject["site_pictures"][0]);
    let answer = world.send((Method::POST, "/posts"), body).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    assert!(answer.json.to_string().contains(LOST), "{}", answer.json);
    let after = world.send((Method::GET, "/posts/allowance"), Value::Null);
    assert_eq!(after.await.json, before);
    assert_eq!(load_subject(&world).await["pictures"], json!([]));
}

#[tokio::test]
async fn delete_old_site_pictures() {
    let world = build_site_world(json!(["https://cdn.example/a.jpg"])).await;
    let told = json!({ "name": "Tally Jar", "offer": "Budget apps" });
    world.send((Method::POST, "/brand/told"), told).await;
    assert_eq!(load_subject(&world).await["site_pictures"], json!([]));
}

async fn start_week(world: &PostWorld, ideas: Value) {
    let answer = world.send((Method::POST, "/plan/writing"), json!({ "ideas": ideas }));
    let answer = answer.await;
    assert_eq!(answer.status, StatusCode::ACCEPTED, "{}", answer.json);
}

async fn list_week_pictures(world: &PostWorld) -> Vec<Value> {
    for _ in 0..200 {
        let week = world.send((Method::GET, "/plan/writing"), Value::Null);
        let week = week.await.json;
        if week["is_running"] == false {
            let rows = week["rows"].as_array().unwrap().iter();
            return rows.map(|row| row["image_key"].clone()).collect();
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    panic!("kilat did not write the week.");
}

#[tokio::test]
async fn write_week_with_pictures() {
    let links = json!([
        "https://cdn.example/a.jpg",
        "https://cdn.example/lost.jpg",
        "https://cdn.example/c.jpg"
    ]);
    let world = build_site_world(links).await;
    let page = world.send((Method::GET, "/plan/ideas"), Value::Null);
    let page = page.await.json;
    let idea = &page["ideas"][0];
    assert_eq!(idea["reason"]["kind"], "subject", "{page}");
    assert_eq!(idea["product"]["image_url"], "https://cdn.example/a.jpg");
    assert_eq!(idea["product"]["image_key"], Value::Null);
    let subject = load_subject(&world).await;
    let keys: Vec<Value> = subject["site_pictures"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["image_key"].clone())
        .collect();
    assert_eq!(idea["picture"]["image_key"], keys[0]);
    start_week(
        &world,
        json!([{ "title": "First", "idea": "First" },
        { "title": "Second", "idea": "Second", "image_key": keys[0] }]),
    )
    .await;
    let shown = list_week_pictures(&world).await;
    assert_eq!(shown, [keys[2].clone(), keys[0].clone()]);
    let choices = load_subject(&world).await["choices"].clone();
    assert_eq!(choices[0]["image_key"], keys[1]);
}

#[tokio::test]
async fn use_other_site_picture() {
    let links = json!(["https://cdn.example/a.jpg", "https://cdn.example/b.jpg"]);
    let world = build_site_world(links).await;
    let post = world.send(
        (Method::POST, "/posts"),
        json!({ "idea": "Scan a receipt" }),
    );
    let post = post.await.json;
    world.wait_for_post(post["id"].as_str().unwrap()).await;
    let path = format!("/posts/{}/pictures", post["id"].as_str().unwrap());
    let choice = world.send((Method::GET, &path), Value::Null).await.json;
    let own = choice["own"].as_array().unwrap();
    assert_eq!(own.len(), 2);
    assert_eq!(own[0]["image_key"], post["product"]["image_key"]);
    assert_eq!(own[1]["image_url"], "https://cdn.example/b.jpg");
    let path = format!("/posts/{}/picture", post["id"].as_str().unwrap());
    let body = json!({ "image_key": own[1]["image_key"] });
    let changed = world.send((Method::PUT, &path), body).await;
    assert_eq!(changed.status, StatusCode::OK, "{}", changed.json);
    let media = &world.accounts.state.marketing.media;
    let key = own[1]["image_key"].as_str().unwrap();
    assert!(media.find_object(key).await.unwrap().is_some());
}
