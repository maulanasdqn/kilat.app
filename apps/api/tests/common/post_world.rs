use std::sync::Arc;
use std::time::Duration;

use axum::http::{Method, StatusCode};
use kilat_api::http::marketing::MarketingState;
use kilat_core::adapter::memory::{MemoryAccountRepository, MemoryPostRepository};
use kilat_core::application::post_service::PostService;
use kilat_core::domain::marketing::ProductDraft;
use serde_json::{json, Value};

use super::account_world::{AccountWorld, Answer};
use super::build_marketing_state;
pub use super::fake_writer::FakeWriter;

pub struct PostWorld {
    pub accounts: AccountWorld,
    pub writer: Arc<FakeWriter>,
    pub posts: Arc<MemoryPostRepository>,
    pub cookie: String,
}

pub fn build_product(title: &str, rank: i32) -> ProductDraft {
    serde_json::from_value(json!({
        "source": "shopify", "source_url": format!("https://glow.com/products/{rank}"),
        "title": title, "price": 1400, "currency": "USD", "sales_rank": rank,
        "description": "Whole beans in a paper bag",
    }))
    .unwrap()
}

impl PostWorld {
    pub async fn build() -> Self {
        Self::build_from(build_marketing_state()).await
    }

    pub async fn build_from(marketing: MarketingState) -> Self {
        Self::build_with(marketing, Arc::default()).await
    }

    pub async fn build_with(marketing: MarketingState, posts: Arc<MemoryPostRepository>) -> Self {
        Self::build_with_people(marketing, (posts, Arc::default())).await
    }

    pub async fn build_with_people(
        mut marketing: MarketingState,
        (posts, people): (Arc<MemoryPostRepository>, Arc<MemoryAccountRepository>),
    ) -> Self {
        let writer = Arc::new(FakeWriter::default());
        marketing.posts.service = Some(Arc::new(PostService::new(posts.clone(), writer.clone())));
        let shops = marketing.shops.clone();
        let accounts = AccountWorld::build_with_people(marketing, people).await;
        for (title, rank) in [("Coffee grinder", 1), ("House Blend 250 g", 2)] {
            let draft = build_product(title, rank);
            shops
                .save_shop_product(&accounts.shop, &draft)
                .await
                .unwrap();
        }
        let cookie = accounts.create_person_session("first@example.com").await;
        let world = Self {
            accounts,
            writer,
            posts,
            cookie,
        };
        let site = json!({ "address": "glow.com" });
        let answer = world.send((Method::POST, "/brand/site"), site).await;
        assert_eq!(answer.status, StatusCode::OK);
        world
    }

    pub async fn send(&self, call: (Method, &str), body: Value) -> Answer {
        self.accounts.send(call, Some(&self.cookie), body).await
    }

    pub async fn wait_for_post(&self, id: &str) -> Value {
        for _ in 0..200 {
            let call = (Method::GET, format!("/posts/{id}"));
            let answer = self.send((call.0, call.1.as_str()), Value::Null).await;
            if answer.json["state"] != "writing" {
                return answer.json;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("The post is not ready.");
    }

    pub async fn create_post(&self, body: Value) -> Value {
        let answer = self.send((Method::POST, "/posts"), body).await;
        assert_eq!(answer.status, StatusCode::CREATED, "{}", answer.json);
        self.wait_for_post(answer.json["id"].as_str().unwrap())
            .await
    }

    pub async fn update_post(&self, post: &Value, (action, body): (&str, Value)) -> Answer {
        let path = format!("/posts/{}/{action}", post["id"].as_str().unwrap());
        self.send((Method::POST, path.as_str()), body).await
    }
}
