#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use chrono::Utc;
use common::post_world::PostWorld;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_port::PostRepository;
use serde_json::{json, Value};

const KEY: &str = "videos/a.mp4";
const OLD: &str = "Fresh coffee for $14.";
const NEW: &str = "Fresh coffee for $17.";

struct VideoWorld {
    posts: PostWorld,
    id: String,
}

impl VideoWorld {
    async fn build() -> Self {
        let posts = PostWorld::build().await;
        let post = posts.create_post(json!({ "idea": "Fresh beans" })).await;
        let id = post["id"].as_str().unwrap().to_string();
        let world = Self { posts, id };
        let words =
            json!({ "first_line": "Fresh coffee.", "text": "Ours do.", "last_line": "Try it." });
        world.send((Method::PUT, "/words"), words).await;
        let mut scenes = world.load("/video").await["scenes"].clone();
        scenes[0]["words"] = json!(OLD);
        let body = json!({ "scenes": scenes });
        let video = world.send((Method::PUT, "/video"), body).await;
        assert_eq!(video["claims"], json!([]), "{video}");
        world
    }

    async fn send(&self, (method, path): (Method, &str), body: Value) -> Value {
        let path = format!("/posts/{}{path}", self.id);
        let answer = self.posts.send((method, &path), body).await;
        assert!(answer.status.is_success(), "{} {}", path, answer.json);
        answer.json
    }

    async fn load(&self, path: &str) -> Value {
        self.send((Method::GET, path), Value::Null).await
    }

    async fn start(&self, path: &str) -> Value {
        self.send((Method::POST, path), Value::Null).await
    }

    async fn save_file(&self, result: Result<String, String>) {
        let files = &self.posts.accounts.state.marketing.post_videos.files;
        let owned = files.claim_file(Utc::now()).await.unwrap().unwrap();
        let end = owned.file.build_end(result);
        assert!(files.save_file_end(owned.post_id, &end).await.unwrap());
    }

    async fn set_shop_price(&self, price: &str) {
        let page = json!({ "script": { "price": price, "choices": "" } });
        *self.posts.accounts.jobs.extracted.lock().unwrap() = Some(page);
        let mut post: Post = serde_json::from_value(self.load("").await).unwrap();
        post.product.price_read_at = None;
        self.posts.posts.save_post(&post).await.unwrap();
    }
}

#[tokio::test]
async fn stop_old_video_price() {
    let world = VideoWorld::build().await;
    world.start("/video/file").await;
    world.save_file(Ok(KEY.into())).await;
    world.set_shop_price("17.00").await;
    assert_eq!(world.load("").await["is_price_old"], json!(true));
    let post = world.start("/price").await;
    assert_eq!(post["claims"], json!([]));
    assert_eq!(post["video"]["claims"][0]["true_sentence"], NEW, "{post}");
    let path = format!("/posts/{}/used", world.id);
    let used = world.posts.send((Method::POST, &path), Value::Null).await;
    assert_eq!(used.status, StatusCode::BAD_REQUEST);
    let video = world.load("/video").await;
    assert_eq!(video["claims"][0]["price"]["doubt"], "changed");
    assert_eq!(video["shop_price"], "$17.00");
    let answer = json!({ "sentence": OLD, "choice": "true" });
    let video = world.send((Method::POST, "/video/claims"), answer).await;
    assert_eq!(video["scenes"][0]["words"], NEW);
    assert_eq!(video["claims"], json!([]));
    let is_open = |post: &Value| post["video"]["claims"].as_array().unwrap().len() == 1;
    assert!(is_open(&world.load("").await));
    let video = world.start("/video/file").await;
    assert_eq!(video["file"]["has_file"], json!(false), "{video}");
    assert!(!is_open(&world.load("").await));
    world.save_file(Ok(KEY.into())).await;
    let state = world.load("/video/state").await;
    assert_eq!(state["words"], "same", "{state}");
    world.start("/used").await;
}

#[tokio::test]
async fn read_price_before_file() {
    let world = VideoWorld::build().await;
    world.set_shop_price("17.00").await;
    let video = world.start("/video/file").await;
    assert_eq!(video["file"], Value::Null);
    assert_eq!(video["claims"][0]["true_sentence"], NEW, "{video}");
    let answer = json!({ "sentence": OLD, "choice": "remove" });
    let video = world.send((Method::POST, "/video/claims"), answer).await;
    assert_eq!(video["claims"], json!([]));
    assert_eq!(world.load("").await["video"]["claims"], json!([]));
}

#[tokio::test]
async fn load_new_post_words() {
    let world = VideoWorld::build().await;
    world.start("/video/file").await;
    world.save_file(Ok(KEY.into())).await;
    let words = json!({ "first_line": "Our beans.", "text": "Ours do.", "last_line": "" });
    world.send((Method::PUT, "/words"), words).await;
    let state = world.load("/video/state").await;
    assert_eq!(state["words"], "old");
    let video = world.start("/video/words").await;
    assert_eq!(video["scenes"][0]["words"], "Our beans.");
    assert_eq!(video["has_old_words"], json!(false));
    assert_eq!(video["file"]["is_current"], json!(false));
}

#[tokio::test]
async fn save_words_of_video() {
    let world = VideoWorld::build().await;
    world.start("/video/file").await;
    world.save_file(Ok(KEY.into())).await;
    let save = |line: &str| {
        let words = json!({ "first_line": line, "text": "Ours do.", "last_line": "" });
        world.send((Method::PUT, "/words"), words)
    };
    save("Our beans.").await;
    let before = world.load("/video").await;
    assert_eq!(before["has_old_words"], json!(true));
    let video = world.send((Method::PUT, "/video/words"), Value::Null).await;
    assert_eq!(video["has_old_words"], json!(false));
    assert_eq!(video["scenes"], before["scenes"]);
    assert_eq!(video["file"]["is_current"], json!(true));
    assert_eq!(world.load("/video/state").await["words"], "same");
    save("Our new beans.").await;
    assert_eq!(world.load("/video/state").await["words"], "old");
}

#[tokio::test]
async fn restore_slot_after_failure() {
    let world = VideoWorld::build().await;
    for _ in 0..4 {
        world.start("/video/file").await;
        world.save_file(Err("No".into())).await;
    }
}
