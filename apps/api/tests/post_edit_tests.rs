#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::post_world::PostWorld;
use serde_json::{json, Value};

const OPEN: &str = "Most bags do not say it.";

async fn build_post(world: &PostWorld) -> Value {
    world
        .create_post(json!({ "ad_id": world.accounts.ad.id }))
        .await
}

#[tokio::test]
async fn use_post_without_claims() {
    let world = PostWorld::build().await;
    let post = build_post(&world).await;
    let early = world.update_post(&post, ("used", Value::Null)).await;
    assert_eq!(early.status, StatusCode::BAD_REQUEST);
    let choice = json!({ "sentence": OPEN, "choice": "true" });
    let changed = world.update_post(&post, ("claims", choice)).await.json;
    let text = "We write the day on each bag. Ours do.";
    assert_eq!(changed["words"]["text"], text);
    assert_eq!(changed["claims"], json!([]));
    let used = world.update_post(&post, ("used", Value::Null)).await;
    assert!(used.json["used_at"].is_string());
}

#[tokio::test]
async fn save_proof_of_sentence() {
    let world = PostWorld::build().await;
    let post = build_post(&world).await;
    let build = |link: &str| json!({ "sentence": OPEN, "choice": "proof", "link": link });
    let bad = world.update_post(&post, ("claims", build("my shop"))).await;
    assert_eq!(bad.status, StatusCode::BAD_REQUEST);
    let link = build("https://glow.com/about");
    let saved = world.update_post(&post, ("claims", link)).await.json;
    assert_eq!(saved["claims"], json!([]));
    assert_eq!(saved["words"], post["words"]);
}

#[tokio::test]
async fn remove_only_sentence() {
    let world = PostWorld::build().await;
    let post = build_post(&world).await;
    let yes = json!({ "sentence": OPEN, "choice": "yes" });
    let bad = world.update_post(&post, ("claims", yes)).await;
    assert_eq!(bad.status, StatusCode::BAD_REQUEST);
    let choice = json!({ "sentence": OPEN, "choice": "remove" });
    let saved = world.update_post(&post, ("claims", choice.clone())).await;
    assert_eq!(saved.json["words"]["text"], "Ours do.");
    let gone = world.update_post(&post, ("claims", choice)).await;
    assert_eq!(gone.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn save_words_of_person() {
    let world = PostWorld::build().await;
    let post = build_post(&world).await;
    let path = format!("/posts/{}/words", post["id"].as_str().unwrap());
    let save = |words| world.send((Method::PUT, path.as_str()), words);
    let words = json!({ "first_line": "Now 20% off.", "text": "Ours do.", "last_line": "" });
    let saved = save(words).await.json;
    assert_eq!(saved["claims"][0]["sentence"], "Now 20% off.");
    assert_eq!(saved["claims"].as_array().map(Vec::len), Some(1));
    let yes = |text: &str| json!({ "sentence": text, "choice": "yes" });
    let kept = world.update_post(&post, ("claims", yes("Now 20% off.")));
    let kept = kept.await.json;
    assert_eq!(
        (&kept["claims"], &kept["words"]),
        (&json!([]), &saved["words"])
    );
    let words = json!({ "first_line": "It heals you.", "text": "Ours do.", "last_line": "" });
    assert_eq!(save(words).await.json["claims"][0]["needs_link"], true);
    let bad = world
        .update_post(&post, ("claims", yes("It heals you.")))
        .await;
    assert_eq!(bad.status, StatusCode::BAD_REQUEST);
    let empty = save(json!({ "first_line": "", "text": "Ours do." })).await;
    assert_eq!(empty.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn stop_after_all_changes() {
    let world = PostWorld::build().await;
    let post = build_post(&world).await;
    let id = post["id"].as_str().unwrap();
    for change in ["first_line", "shorter"] {
        let body = json!({ "change": change });
        let answer = world.update_post(&post, ("changes", body)).await;
        assert_eq!(answer.status, StatusCode::OK);
        assert_eq!(world.wait_for_post(id).await["state"], "ready");
    }
    let body = json!({ "change": "again" });
    let answer = world.update_post(&post, ("changes", body)).await;
    assert_eq!(answer.status, StatusCode::PAYMENT_REQUIRED);
}

#[tokio::test]
async fn write_with_own_picture() {
    let world = PostWorld::build().await;
    let body = json!({ "idea": "New decaf", "product_text": "Decaf beans from my shop" });
    let missing = world.send((Method::POST, "/posts"), body.clone()).await;
    assert_eq!(missing.status, StatusCode::BAD_REQUEST);
    let bad = world
        .send((Method::POST, "/posts/pictures"), body.clone())
        .await;
    assert_eq!(bad.status, StatusCode::BAD_REQUEST);
    let mut body = body;
    body["image_key"] = json!(format!("images/{}", "a".repeat(64)));
    let post = world.create_post(body).await;
    assert_eq!(post["product"]["title"], "Decaf beans from my shop");
}

#[tokio::test]
async fn restore_words_and_claims() {
    let world = PostWorld::build().await;
    let post = build_post(&world).await;
    let none = world.update_post(&post, ("before", Value::Null)).await;
    assert_eq!(none.status, StatusCode::NOT_FOUND);
    let choice = json!({ "sentence": OPEN, "choice": "remove" });
    let saved = world.update_post(&post, ("claims", choice)).await.json;
    let restored = world.update_post(&post, ("before", Value::Null)).await.json;
    assert_eq!(restored["words"], post["words"]);
    assert_eq!(restored["claims"], post["claims"]);
    let again = world.update_post(&post, ("before", Value::Null)).await.json;
    assert_eq!(again["words"], saved["words"]);
    assert_eq!(again["claims"], json!([]));
}

#[tokio::test]
async fn send_wish_to_writer() {
    let world = PostWorld::build().await;
    let post = build_post(&world).await;
    let empty = json!({ "change": "wish", "wish": " " });
    let answer = world.update_post(&post, ("changes", empty)).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    let wish = json!({ "change": "wish", "wish": "Free shipping from $30" });
    let answer = world.update_post(&post, ("changes", wish)).await;
    assert_eq!(answer.status, StatusCode::OK);
    let changed = world.wait_for_post(post["id"].as_str().unwrap()).await;
    let claims = changed["claims"].as_array().unwrap();
    let own: Vec<&Value> = claims.iter().filter(|row| row["is_own"] == true).collect();
    assert_eq!(own.len(), 1);
    assert_eq!(own[0]["sentence"], "Free shipping from $30");
    let requests = world.writer.requests.lock().unwrap();
    let (change, words) = requests.last().unwrap().change.clone().unwrap();
    assert_eq!(change.wish.as_deref(), Some("Free shipping from $30"));
    assert_eq!(words.last_line, "Try one bag");
}

#[tokio::test]
async fn save_letters_as_change() {
    let world = PostWorld::build().await;
    let post = build_post(&world).await;
    let path = format!("/posts/{}/words", post["id"].as_str().unwrap());
    let save = |mut words: Value, is_same_change: bool| {
        words["is_same_change"] = json!(is_same_change);
        world.send((Method::PUT, path.as_str()), words)
    };
    let half = json!({ "first_line": "Our de", "text": "Ours do.", "last_line": "" });
    save(half.clone(), false).await;
    let mut full = half;
    full["first_line"] = json!("Our decaf");
    let saved = save(full.clone(), true).await.json;
    assert_eq!(saved["words"], full);
    assert_eq!(saved["before"]["words"], post["words"]);
    let undone = save(post["words"].clone(), true).await.json;
    assert_eq!(undone["claims"], post["claims"]);
}
