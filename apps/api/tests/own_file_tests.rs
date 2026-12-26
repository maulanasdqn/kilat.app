#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use common::post_world::PostWorld;
use http_body_util::BodyExt;
use kilat_api::http::build_router;
use kilat_core::domain::media::MediaObject;
use kilat_core::domain::post_port::PostRepository;
use serde_json::{json, Value};
use tower::ServiceExt;
use uuid::Uuid;

const COUNT: &str = "/account/work";
const SIZE: &str = "/account/work/size";
const MAIL: &str = "/account/work/mail";
const FILE: &str = "/api/v1/account/work/file";

async fn load_file(world: &PostWorld, cookie: Option<&str>) -> (StatusCode, String) {
    let request = Request::builder().uri(FILE);
    let request = request.header("cookie", cookie.unwrap_or_default());
    let request = request.body(Body::empty()).unwrap();
    let answer = build_router(world.accounts.state.clone()).oneshot(request);
    let answer = answer.await.unwrap();
    let status = answer.status();
    let bytes = answer.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&bytes).to_string())
}

async fn find_brand(world: &PostWorld) -> Uuid {
    let (_, token) = world.cookie.split_once('=').unwrap();
    let service = &world.accounts.state.accounts.service;
    service
        .find_session(token)
        .await
        .unwrap()
        .unwrap()
        .tenant
        .id
}

async fn save_photo(world: &PostWorld) {
    let brand = find_brand(world).await;
    let posts = world.posts.list_posts(brand).await.unwrap();
    let mut post = posts.into_iter().next().unwrap();
    post.product.image_key = Some("images/cup".to_string());
    world.posts.save_post(&post).await.unwrap();
}

async fn save_media(world: &PostWorld) {
    let photo = MediaObject {
        bytes: b"photo of a cup".to_vec(),
        content_type: "image/jpeg".to_string(),
    };
    let media = &world.accounts.state.marketing.media;
    media.save_object("images/cup", &photo).await.unwrap();
}

#[tokio::test]
async fn download_words_and_photo() {
    let world = PostWorld::build().await;
    let cookie = world.cookie.clone();
    let empty = world.send((Method::GET, COUNT), Value::Null).await;
    assert_eq!(empty.json["posts"], 0);
    assert_eq!(
        load_file(&world, Some(&cookie)).await.0,
        StatusCode::NOT_FOUND
    );
    world.create_post(json!({ "idea": "Fresh beans" })).await;
    save_photo(&world).await;
    let (status, text) = load_file(&world, Some(&cookie)).await;
    assert_eq!(status, StatusCode::OK);
    assert!(text.contains("missing files.txt"), "{text}");
    save_media(&world).await;
    let (_, text) = load_file(&world, Some(&cookie)).await;
    assert!(text.contains("/photo.jpg") && text.contains("photo of a cup"));
    assert!(text.contains("Ours do.") && !text.contains("missing files.txt"));
}

#[tokio::test]
async fn measure_only_saved_files() {
    let world = PostWorld::build().await;
    let size = world.send((Method::GET, SIZE), Value::Null).await;
    assert_eq!(size.status, StatusCode::NOT_FOUND);
    world.create_post(json!({ "idea": "Fresh beans" })).await;
    save_photo(&world).await;
    let count = world.send((Method::GET, COUNT), Value::Null).await;
    assert_eq!(count.json, json!({ "posts": 1 }));
    let empty = world.send((Method::GET, SIZE), Value::Null).await.json;
    assert_eq!(empty["pictures"], 0);
    save_media(&world).await;
    let size = world.send((Method::GET, SIZE), Value::Null).await.json;
    assert_eq!([&size["pictures"], &size["videos"]], [1, 0]);
    let bytes = |size: &Value| size["bytes"].as_u64().unwrap();
    assert_eq!(bytes(&size), bytes(&empty) + 14);
    assert_eq!(size["can_mail"], true);
}

#[tokio::test]
async fn send_link_to_work() {
    let world = PostWorld::build().await;
    let empty = world.send((Method::POST, MAIL), Value::Null).await;
    assert_eq!(empty.status, StatusCode::NOT_FOUND);
    world.create_post(json!({ "idea": "Fresh beans" })).await;
    for _ in 0..3 {
        let sent = world.send((Method::POST, MAIL), Value::Null).await;
        assert_eq!(sent.status, StatusCode::NO_CONTENT);
    }
    let mails = world.accounts.mailer.list_mails();
    let mail = mails.last().unwrap();
    assert_eq!(mail.to, "first@example.com");
    let brand = find_brand(&world).await;
    let link = format!("/open/{brand}?to=/settings/account/work");
    assert!(mail.text.contains(&link), "{}", mail.text);
    let last = world.send((Method::POST, MAIL), Value::Null).await;
    assert_eq!(last.status, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn show_only_own_work() {
    let world = PostWorld::build().await;
    world.create_post(json!({ "idea": "Fresh beans" })).await;
    let other = world
        .accounts
        .create_person_session("tess@example.com")
        .await;
    let (status, text) = load_file(&world, Some(&other)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(!text.contains("Fresh beans"));
    assert_eq!(load_file(&world, None).await.0, StatusCode::UNAUTHORIZED);
}
