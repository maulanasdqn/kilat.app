#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use std::time::Duration;

use axum::http::{Method, StatusCode};
use common::post_world::PostWorld;
use common::question_world::{build_world, load_questions};
use serde_json::{json, Value};

const IDEAS: &str = "/plan/ideas";
const WRITING: &str = "/plan/writing";

async fn load_json(world: &PostWorld, path: &str) -> Value {
    let answer = world.send((Method::GET, path), Value::Null).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
    answer.json
}

async fn write_idea(world: &PostWorld, idea: Value) -> Value {
    let body = json!({ "ideas": [idea] });
    let answer = world.send((Method::POST, WRITING), body).await;
    assert_eq!(answer.status, StatusCode::ACCEPTED, "{}", answer.json);
    for _ in 0..400 {
        let batch = load_json(world, WRITING).await;
        if batch["is_running"] == false {
            assert_eq!(batch["ready"], 1, "{batch}");
            let id = batch["rows"][0]["post_id"].as_str().unwrap();
            return load_json(world, &format!("/posts/{id}")).await;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    panic!("The post is not ready.");
}

fn find_kind<'a>(page: &'a Value, kind: &str) -> Option<&'a Value> {
    let mut ideas = page["ideas"].as_array().unwrap().iter();
    ideas.find(|idea| idea["reason"]["kind"] == kind)
}

#[tokio::test]
async fn show_next_angle() {
    let world = PostWorld::build().await;
    let page = load_json(&world, IDEAS).await;
    let first = &page["ideas"][0];
    let angle = &first["reason"]["angle"];
    let idea = json!({ "title": "Say why", "theme": "Say why",
        "product_id": first["product_id"], "angle": angle });
    let post = write_idea(&world, idea).await;
    assert_eq!(&post["angle"], angle);
    let path = format!("/posts/{}/used", post["id"].as_str().unwrap());
    world.send((Method::POST, &path), Value::Null).await;
    let page = load_json(&world, IDEAS).await;
    let mut ideas = page["ideas"].as_array().unwrap().iter();
    let again = ideas.find(|idea| idea["product_id"] == first["product_id"]);
    let reason = &again.unwrap()["reason"];
    assert_ne!(&reason["angle"], angle);
    assert_eq!(reason["last_days"], 0);
    assert_eq!(reason["is_again"], false);
}

#[tokio::test]
async fn write_answer_for_buyer() {
    let (world, _) = build_world(5).await;
    load_questions(&world, "").await;
    let page = load_json(&world, IDEAS).await;
    let found = find_kind(&page, "question").unwrap();
    let text = found["reason"]["text"].as_str().unwrap();
    let id = &found["question_id"];
    let idea = json!({ "title": text, "question_id": id, "product_id": found["product_id"] });
    let post = write_idea(&world, idea).await;
    assert_eq!(&post["question_id"], id);
    let path = format!("/posts/{}/used", post["id"].as_str().unwrap());
    world.send((Method::POST, &path), Value::Null).await;
    let page = load_json(&world, IDEAS).await;
    let next = find_kind(&page, "question");
    assert!(next.is_none_or(|idea| &idea["question_id"] != id));
}
