#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::post_world::PostWorld;
use serde_json::{json, Value};

async fn build_checked_post(world: &PostWorld) -> String {
    let post = world.create_post(json!({ "idea": "Fresh beans" })).await;
    let sentences = post["claims"].as_array().unwrap().clone();
    for claim in sentences {
        let body = json!({ "sentence": claim["sentence"], "choice": "remove" });
        let answer = world.update_post(&post, ("claims", body)).await;
        assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
    }
    post["id"].as_str().unwrap().to_string()
}

async fn load_video(world: &PostWorld, id: &str) -> Value {
    let path = format!("/posts/{id}/video");
    let answer = world.send((Method::GET, &path), Value::Null).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
    answer.json
}

async fn save_scenes(world: &PostWorld, id: &str, scenes: &Value) -> (StatusCode, Value) {
    let path = format!("/posts/{id}/video");
    let body = json!({ "scenes": scenes });
    let answer = world.send((Method::PUT, &path), body).await;
    (answer.status, answer.json)
}

#[tokio::test]
async fn read_scenes_first() {
    let world = PostWorld::build().await;
    let id = build_checked_post(&world).await;
    let video = load_video(&world, &id).await;
    let scenes = video["scenes"].as_array().unwrap();
    assert_eq!(scenes.first().unwrap()["words"], video["title"]);
    assert_eq!(scenes.last().unwrap()["words"], "Try one bag");
    assert_eq!(video["claims"], json!([]));
    assert!(video["seconds"].as_i64().unwrap() >= 6);
}

#[tokio::test]
async fn accept_changed_scenes() {
    let world = PostWorld::build().await;
    let id = build_checked_post(&world).await;
    let mut scenes = load_video(&world, &id).await["scenes"].clone();
    scenes[0]["words"] = json!("We sold 900 bags last week");
    let (status, video) = save_scenes(&world, &id, &scenes).await;
    assert_eq!(status, StatusCode::OK, "{video}");
    let claim = &video["claims"][0]["sentence"];
    assert_eq!(claim, "We sold 900 bags last week");
    let path = format!("/posts/{id}/video/claims");
    let remove = json!({ "sentence": claim, "choice": "remove" });
    let answer = world.send((Method::POST, &path), remove).await;
    assert_eq!(answer.json["scenes"].as_array().unwrap().len(), 2);
    let (_, video) = save_scenes(&world, &id, &scenes).await;
    let yes = json!({ "sentence": claim, "choice": "yes" });
    let answer = world.send((Method::POST, &path), yes).await;
    assert_eq!(answer.json["claims"], json!([]), "{}", answer.json);
    assert_eq!(load_video(&world, &id).await["scenes"], video["scenes"]);
    let (status, _) = save_scenes(&world, &id, &json!([])).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn show_looks_of_scenes() {
    let world = PostWorld::build().await;
    let id = build_checked_post(&world).await;
    let mut scenes = load_video(&world, &id).await["scenes"].clone();
    scenes[0]["words"] = json!("Each bag has 340 g");
    let path = format!("/posts/{id}/video/looks");
    let body = json!({ "scenes": scenes });
    let answer = world.send((Method::POST, &path), body).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
    let looks = answer.json.as_array().unwrap();
    assert_eq!(looks.len(), scenes.as_array().unwrap().len());
    assert_eq!(
        looks[0]["rows"][0]["lines"],
        json!(["Each bag has", "340 g"])
    );
    assert!(looks[0]["back"].as_str().unwrap().starts_with('#'));
    let saved = load_video(&world, &id).await;
    assert_ne!(saved["scenes"][0]["words"], "Each bag has 340 g");
    let gone = json!([{ "words": "Fresh", "image_key": "shots/gone.png" }]);
    let answer = world
        .send((Method::POST, &path), json!({ "scenes": gone }))
        .await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST, "{}", answer.json);
}
