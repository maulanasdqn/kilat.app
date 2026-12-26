use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use chrono::{Duration, Utc};
use http_body_util::BodyExt;
use kilat_api::http::build_router;
use serde_json::{json, Value};
use tower::ServiceExt;

use super::account_world::Answer;
use super::post_world::PostWorld;

pub const LINK: &str = "https://www.facebook.com/ads/library/?id=123";
pub const PICTURES: &str = "/ads/added/pictures";
pub const WORDS: &str = "We roast each morning\nOrder before noon";

pub async fn send_picture(world: &PostWorld, call: (Method, &str), text: &str) -> Value {
    let bytes = [b"\x89PNG\r\n\x1a\n", text.as_bytes()].concat();
    let request = Request::builder()
        .method(call.0)
        .uri(format!("/api/v1{}", call.1))
        .header("cookie", &world.cookie)
        .body(Body::from(bytes))
        .unwrap();
    let app = build_router(world.accounts.state.clone());
    let answer = app.oneshot(request).await.unwrap();
    assert_eq!(answer.status(), StatusCode::OK);
    let bytes = answer.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

pub fn read_id(ad: &Value) -> String {
    ad["id"].as_str().unwrap().to_string()
}

pub async fn send_words(world: &PostWorld, id: &str, words: &str) -> Answer {
    let body = json!({ "brand": "Ember & Oak", "words": words });
    let path = format!("/ads/added/{id}");
    world.send((Method::PUT, path.as_str()), body).await
}

pub async fn save_added(world: &PostWorld, id: &str) -> Value {
    let body = json!({ "kind": "ad", "target_id": id, "title": "Ad" });
    let saved = world.send((Method::POST, "/bookmarks"), body).await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.json);
    saved.json
}

pub async fn load(world: &PostWorld, path: &str) -> Answer {
    world.send((Method::GET, path), Value::Null).await
}

pub async fn load_picture(world: &PostWorld, key: &str) -> StatusCode {
    load(world, &format!("/media/{key}")).await.status
}

pub async fn send_link(world: &PostWorld, link: &str) -> Answer {
    let call = (Method::POST, "/ads/added/links");
    world.send(call, json!({ "link": link })).await
}

pub fn set_meta_page(world: &PostWorld, body: Option<&str>) {
    let ad = json!([{ "id": "123", "brand": "Ember & Oak", "body": body,
        "image_url": "https://cdn.example/oak.png",
        "start_date": (Utc::now() - Duration::days(94)).timestamp() }]);
    let page = json!({ "script": ad.to_string() });
    *world.accounts.jobs.extracted.lock().unwrap() = Some(page);
}

pub async fn list_idea_ads(world: &PostWorld) -> Vec<Value> {
    let page = load(world, "/plan/ideas").await.json;
    let ideas = page["ideas"].as_array().unwrap().iter();
    let ads = ideas.map(|idea| idea["ad_id"].clone());
    ads.filter(|id| !id.is_null()).collect()
}
