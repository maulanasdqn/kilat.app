#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use std::sync::Arc;

use async_trait::async_trait;
use axum::http::{Method, StatusCode};
use uuid::Uuid;

use common::build_marketing_state;
use common::post_world::PostWorld;
use kilat_core::domain::brand_voice::{BrandReader, BrandVoice};
use kilat_core::domain::error::DomainError;
use serde_json::{json, Value};

const OFFER: &str = "Tally Jar, a private budget app for iPhone";

struct FakeReader;

#[async_trait]
impl BrandReader for FakeReader {
    async fn read_voice(&self, _: Uuid, site_text: &str) -> Result<BrandVoice, DomainError> {
        let voice = BrandVoice {
            search_words: vec!["budget app".into()],
            price: "$4.99 a month".into(),
            example: "Scan a receipt in five seconds".into(),
            ..BrandVoice::default()
        };
        Ok(voice.build_clean(site_text))
    }
}

async fn build_app_world() -> PostWorld {
    let mut marketing = build_marketing_state();
    marketing.brand_state.reader = Some(Arc::new(FakeReader));
    let world = PostWorld::build_from(marketing).await;
    let site = json!({ "script": {
        "name": "Tally Jar", "description": "A private budget app for iPhone", "language": "en",
        "texts": ["All of it for $4.99 a month"], "products": []
    }});
    let jobs = &world.accounts.jobs;
    *jobs.extracted.lock().unwrap() = Some(site);
    let address = json!({ "address": "tallyjar.example" });
    let answer = world.send((Method::POST, "/brand/site"), address).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
    *jobs.extracted.lock().unwrap() = None;
    world
}

async fn load_own(world: &PostWorld) -> Value {
    let own = world.send((Method::GET, "/posts/products"), Value::Null);
    own.await.json
}

fn build_key(letter: &str) -> String {
    format!("images/{}", letter.repeat(64))
}

#[tokio::test]
async fn show_brand_as_subject() {
    let world = build_app_world().await;
    let own = load_own(&world).await;
    assert_eq!(own["is_reading"], json!(false));
    assert_eq!(own["products"], json!([]));
    assert_eq!(own["subject"]["text"], OFFER);
    assert_eq!(own["subject"]["price"], "$4.99 a month");
    assert_eq!(own["subject"]["example"], "Scan a receipt in five seconds");
}

#[tokio::test]
async fn write_second_post_faster() {
    let world = build_app_world().await;
    let idea = json!({ "idea": "Scan a receipt" });
    let answer = world.send((Method::POST, "/posts"), idea.clone()).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    let first = json!({
        "idea": "Scan a receipt", "product_text": OFFER, "image_key": build_key("a"),
    });
    let answer = world.send((Method::POST, "/posts"), first).await;
    assert_eq!(answer.status, StatusCode::CREATED, "{}", answer.json);
    let post = world
        .wait_for_post(answer.json["id"].as_str().unwrap())
        .await;
    assert_eq!(post["product"]["title"], OFFER);
    let answer = world.send((Method::POST, "/posts"), idea).await;
    assert_eq!(answer.status, StatusCode::CREATED, "{}", answer.json);
    assert_eq!(answer.json["product"]["title"], OFFER);
    assert_eq!(answer.json["product"]["image_key"], build_key("a"));
    world
        .wait_for_post(answer.json["id"].as_str().unwrap())
        .await;
    let requests = world.writer.requests.lock().unwrap().clone();
    let facts = &requests.last().unwrap().facts;
    assert_eq!(facts.product_text, "Price: $4.99 a month");
}

#[tokio::test]
async fn save_words_of_person() {
    let world = build_app_world().await;
    let body = json!({
        "idea": "Scan a receipt", "product_text": "A jar for each goal",
        "image_key": build_key("b"), "has_no_price": true,
    });
    let answer = world.send((Method::POST, "/posts"), body).await;
    assert_eq!(answer.status, StatusCode::CREATED, "{}", answer.json);
    let subject = load_own(&world).await["subject"].clone();
    assert_eq!(subject["text"], "A jar for each goal");
    assert_eq!(subject["price"], "");
    assert_eq!(subject["pictures"], json!([build_key("b")]));
}
