#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use chrono::{Duration, Utc};
use common::added_world::{
    list_idea_ads, load, load_picture, read_id, save_added, send_link, send_picture, send_words,
    set_meta_page, LINK, PICTURES, WORDS,
};
use common::post_world::PostWorld;
use kilat_api::http::marketing::boards::lost_ads::delete_lost_ads;
use serde_json::{json, Value};

async fn reject_calls(world: &PostWorld, id: &str) {
    let ad = json!({ "ad_id": id });
    let calls = [
        (
            Method::POST,
            "/bookmarks".to_string(),
            json!({ "kind": "ad", "target_id": id, "title": "Ad" }),
        ),
        (Method::POST, "/posts".into(), ad.clone()),
        (Method::POST, "/brand/hidden".into(), ad),
        (
            Method::PUT,
            format!("/ads/added/{id}"),
            json!({ "words": WORDS }),
        ),
    ];
    for (method, path, body) in calls {
        let answer = world.send((method, path.as_str()), body).await;
        assert_eq!(answer.status, StatusCode::NOT_FOUND, "{path}");
    }
}

#[tokio::test]
async fn hide_ad_from_others() {
    let mut world = PostWorld::build().await;
    let added = send_picture(&world, (Method::POST, PICTURES), "a").await;
    let id = read_id(&added["ad"]);
    assert_eq!(added["has_words"], false);
    assert_eq!(send_words(&world, &id, WORDS).await.status, StatusCode::OK);
    save_added(&world, &id).await;
    let page = format!("/ads/{id}");
    assert_eq!(
        load(&world, &page).await.json["title"],
        "We roast each morning"
    );
    assert_eq!(list_idea_ads(&world).await, [json!(id)]);
    let second = world.accounts.create_person_session("second@example.com");
    world.cookie = second.await;
    let site = json!({ "address": "glow.com" });
    world.send((Method::POST, "/brand/site"), site).await;
    for path in [
        page.clone(),
        format!("{page}/reasons"),
        format!("{page}/versions"),
        format!("/ads/added/{id}"),
    ] {
        let answer = load(&world, &path).await;
        assert_eq!(answer.status, StatusCode::NOT_FOUND, "{path}");
    }
    let found = load(&world, "/ads?min_days=0&q=roast").await.json;
    let mut rows = found["data"].as_array().unwrap().iter();
    assert!(rows.all(|row| row["id"] != json!(id)), "{found}");
    assert_eq!(list_idea_ads(&world).await, Vec::<Value>::new());
    reject_calls(&world, &id).await;
    let same = send_picture(&world, (Method::POST, PICTURES), "a").await;
    assert_ne!(same["ad"]["id"], json!(id));
    assert_ne!(same["ad"]["image_key"], added["ad"]["image_key"]);
}

#[tokio::test]
async fn save_link_one_time() {
    let world = PostWorld::build().await;
    set_meta_page(&world, Some(WORDS));
    let first = send_link(&world, LINK).await.json;
    assert_eq!(first["has_words"], true);
    assert_eq!(first["ad"]["days_running"], 94);
    assert_eq!(first["ad"]["image_url"], Value::Null);
    let key = first["ad"]["image_key"].as_str().unwrap();
    assert_eq!(load_picture(&world, key).await, StatusCode::OK);
    let id = read_id(&first["ad"]);
    let saved = save_added(&world, &id).await;
    let again = send_link(&world, &format!("{LINK}&country=US")).await.json;
    assert_eq!(read_id(&again["ad"]), id);
    let board = json!({ "name": "Other" });
    world.send((Method::POST, "/folders"), board).await;
    assert_eq!(
        save_added(&world, &id).await["folder"]["id"],
        saved["folder"]["id"]
    );
    let rows = load(&world, "/bookmarks").await.json;
    assert_eq!(rows.as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn reject_unread_links() {
    let world = PostWorld::build().await;
    let text = "kilat cannot read this link. Add a screenshot of the ad.";
    for link in ["https://www.tiktok.com/@brand/video/1", LINK] {
        let answer = send_link(&world, link).await;
        assert_eq!(answer.status, StatusCode::BAD_REQUEST, "{link}");
        assert_eq!(answer.json["error"], text);
    }
    set_meta_page(&world, None);
    let added = send_link(&world, LINK).await.json;
    assert_eq!(added["has_words"], false);
    let id = read_id(&added["ad"]);
    let answer = send_words(&world, &id, "Fresh beans").await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    assert_eq!(send_words(&world, &id, WORDS).await.status, StatusCode::OK);
    let again = send_link(&world, LINK).await.json;
    assert_eq!(again["ad"]["body"], WORDS);
}

#[tokio::test]
async fn write_own_version() {
    let world = PostWorld::build().await;
    let added = send_picture(&world, (Method::POST, PICTURES), "a").await;
    let id = read_id(&added["ad"]);
    let start = json!({ "ad_id": id });
    let answer = world.send((Method::POST, "/posts"), start.clone()).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    send_words(&world, &id, WORDS).await;
    let post = world.create_post(start).await;
    assert_eq!(
        (&post["state"], &post["ad_id"]),
        (&json!("ready"), &json!(id))
    );
}

#[tokio::test]
async fn delete_ad_with_picture() {
    let world = PostWorld::build().await;
    let state = &world.accounts.state;
    let added = send_picture(&world, (Method::POST, PICTURES), "a").await;
    let id = read_id(&added["ad"]);
    let first = added["ad"]["image_key"].as_str().unwrap().to_string();
    let path = format!("/ads/added/{id}/picture");
    let changed = send_picture(&world, (Method::PUT, &path), "b").await;
    let key = changed["ad"]["image_key"].as_str().unwrap().to_string();
    assert_eq!(load_picture(&world, &first).await, StatusCode::NOT_FOUND);
    send_words(&world, &id, WORDS).await;
    let saved = save_added(&world, &id).await;
    let later = Utc::now() + Duration::days(2);
    delete_lost_ads(state, later).await.unwrap();
    assert_eq!(load_picture(&world, &key).await, StatusCode::OK);
    let (folder, bookmark) = (read_id(&saved["folder"]), read_id(&saved["bookmark"]));
    let path = format!("/folders/{folder}/bookmarks/{bookmark}");
    world
        .send((Method::DELETE, path.as_str()), Value::Null)
        .await;
    delete_lost_ads(state, Utc::now()).await.unwrap();
    assert_eq!(load_picture(&world, &key).await, StatusCode::OK);
    delete_lost_ads(state, Utc::now() + Duration::minutes(2))
        .await
        .unwrap();
    assert_eq!(load_picture(&world, &key).await, StatusCode::NOT_FOUND);
    let page = load(&world, &format!("/ads/{id}")).await;
    assert_eq!(page.status, StatusCode::NOT_FOUND);
}
