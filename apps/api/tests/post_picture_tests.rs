#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use std::sync::Arc;

use axum::http::{Method, StatusCode};
use common::account_world::Answer;
use common::build_marketing_state;
use common::post_world::PostWorld;
use kilat_core::domain::media::{build_image_key, MediaObject};
use kilat_core::domain::media_port::MediaStore;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_port::PostRepository;
use serde_json::{json, Value};

const HOUSE: &str = "https://cdn.example/house.jpg";
const CUP: &str = "https://cdn.example/cup.jpg";

struct PictureWorld {
    world: PostWorld,
    media: Arc<dyn MediaStore>,
    id: String,
}

impl PictureWorld {
    async fn build() -> Self {
        let marketing = build_marketing_state();
        let media = marketing.media.clone();
        let world = PostWorld::build_from(marketing).await;
        let post = world.create_post(json!({ "idea": "Fresh beans" })).await;
        let id = post["id"].as_str().unwrap().to_string();
        let mut post: Post = serde_json::from_value(post).unwrap();
        post.product.image_url = Some(HOUSE.into());
        post.product.image_key = Some(build_image_key(HOUSE));
        post.product.photos = vec![HOUSE.into(), CUP.into()];
        post.claims = Vec::new();
        world.posts.save_post(&post).await.unwrap();
        Self { world, media, id }
    }

    async fn save_photo(&self, url: &str) -> String {
        let key = build_image_key(url);
        let object = MediaObject {
            bytes: vec![1],
            content_type: "image/jpeg".into(),
        };
        self.media.save_object(&key, &object).await.unwrap();
        key
    }

    async fn save_picture(&self, key: &str) -> Answer {
        let path = format!("/posts/{}/picture", self.id);
        let body = json!({ "image_key": key });
        self.world.send((Method::PUT, path.as_str()), body).await
    }

    async fn list_pictures(&self) -> Value {
        let path = format!("/posts/{}/pictures", self.id);
        let call = (Method::GET, path.as_str());
        self.world.send(call, Value::Null).await.json
    }

    async fn update_post(&self, (action, body): (&str, Value)) -> Answer {
        let post = json!({ "id": self.id });
        self.world.update_post(&post, (action, body)).await
    }
}

fn build_plan() -> Value {
    json!({ "places": ["instagram"], "time": { "kind": "hour" }, "time_zone": "UTC" })
}

#[tokio::test]
async fn use_photo_of_shop() {
    let shop = PictureWorld::build().await;
    let words = json!({ "first_line": "Fresh beans", "text": "Ours do.", "last_line": "" });
    let path = format!("/posts/{}/words", shop.id);
    shop.world.send((Method::PUT, path.as_str()), words).await;
    let old = shop.update_post(("plan", build_plan())).await;
    assert_eq!(old.status, StatusCode::OK, "{}", old.json);
    let rows = shop.list_pictures().await;
    assert_eq!(rows["own"], json!([]));
    assert_eq!(rows["shop"][1]["image_url"], CUP);
    let cup = shop.save_photo(CUP).await;
    let new = shop.save_picture(&cup).await;
    assert_eq!(new.status, StatusCode::OK, "{}", new.json);
    assert_eq!(new.json["product"]["image_key"], cup.as_str());
    for part in ["words", "plan", "plan_time", "changes_left", "claims"] {
        assert_eq!(new.json[part], old.json[part], "{part}");
    }
    assert_eq!(shop.list_pictures().await["shop"], rows["shop"]);
}

#[tokio::test]
async fn reject_unknown_picture() {
    let shop = PictureWorld::build().await;
    let other = shop.save_photo("https://other.example/one.jpg").await;
    let answer = shop.save_picture(&other).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    let answer = shop.save_picture("videos/one.mp4").await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn use_own_picture() {
    let shop = PictureWorld::build().await;
    let own = build_image_key("own");
    let about = json!({ "idea": "New decaf", "product_text": "Decaf beans", "image_key": own });
    shop.world.create_post(about).await;
    let rows = shop.list_pictures().await;
    assert_eq!(rows["own"][0]["image_key"], own.as_str());
    let new = shop.save_picture(&own).await;
    assert_eq!(new.json["product"]["image_key"], own.as_str());
    let posted = shop.update_post(("plan", build_plan())).await;
    assert_eq!(posted.status, StatusCode::OK, "{}", posted.json);
    shop.update_post(("posted", json!({ "place": "instagram" })))
        .await;
    let late = shop.save_picture(&build_image_key(HOUSE)).await;
    assert_eq!(late.status, StatusCode::CONFLICT, "{}", late.json);
}

#[tokio::test]
async fn start_video_with_picture() {
    let shop = PictureWorld::build().await;
    shop.save_photo(HOUSE).await;
    let cup = shop.save_photo(CUP).await;
    let path = format!("/posts/{}/video", shop.id);
    let load = || shop.world.send((Method::GET, path.as_str()), Value::Null);
    let scenes = load().await.json["scenes"].clone();
    let house = build_image_key(HOUSE);
    assert_eq!(scenes[0]["image_key"], house.as_str(), "{scenes}");
    let body = json!({ "scenes": scenes });
    let saved = shop.world.send((Method::PUT, path.as_str()), body).await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.json);
    let new = shop.save_picture(&cup).await;
    assert_eq!(new.status, StatusCode::OK, "{}", new.json);
    let video = load().await.json;
    assert_eq!(video["scenes"][0]["image_key"], cup.as_str(), "{video}");
    assert_eq!(video["scenes"][0]["words"], scenes[0]["words"]);
}
