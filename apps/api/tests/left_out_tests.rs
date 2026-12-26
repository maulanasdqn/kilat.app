#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::Method;
use common::post_world::PostWorld;
use common::question_world::{build_world, load_questions, save_brand};
use serde_json::{json, Value};

async fn save_left_out(world: &PostWorld, parts: Vec<String>) -> Value {
    let brand = json!({
        "step": "done", "name": "Harbor", "offer": "Coffee", "product_types": ["Coffee beans"],
        "left_out": parts
    });
    let answer = world.send((Method::PUT, "/brand"), brand).await;
    json!({ "status": answer.status.as_u16(), "left_out": answer.json["left_out"] })
}

#[tokio::test]
async fn write_without_left_words() {
    let world = PostWorld::build().await;
    save_brand(&world).await;
    let saved = save_left_out(&world, vec!["Most bags, coffee grinder".into()]).await;
    assert_eq!(saved["left_out"], json!(["Most bags", "coffee grinder"]));
    let post = world.create_post(json!({ "idea": "Fresh" })).await;
    let requests = world.writer.requests.lock().unwrap().clone();
    assert_eq!(requests.len(), 2, "{requests:?}");
    assert_eq!(requests[0].left_out, ["Most bags", "coffee grinder"]);
    assert_eq!(requests[1].found_words, ["Most bags"]);
    assert_eq!(post["state"], "ready");
    let path = format!("/posts/{}/left-words", post["id"].as_str().unwrap());
    let found = world.send((Method::GET, &path), Value::Null).await;
    assert_eq!(found.json, json!({ "words": ["Most bags"] }));
}

#[tokio::test]
async fn stop_long_list() {
    let world = PostWorld::build().await;
    let parts = |count: usize| (0..count).map(|number| format!("word {number}")).collect();
    assert_eq!(save_left_out(&world, parts(20)).await["status"], 200);
    assert_eq!(save_left_out(&world, parts(21)).await["status"], 400);
}

#[tokio::test]
async fn hide_questions_about_topic() {
    let (world, _) = build_world(5).await;
    let page = load_questions(&world, "").await;
    let first = page["items"][0]["text"].as_str().unwrap().to_string();
    save_left_out(&world, vec![first.clone()]).await;
    let after = load_questions(&world, "").await;
    assert_eq!(
        after["total"].as_u64().unwrap() + 1,
        page["total"].as_u64().unwrap()
    );
    assert!(!after["items"].to_string().contains(&first));
}
