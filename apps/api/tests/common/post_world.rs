use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::http::{Method, StatusCode};
use kilat_api::http::marketing::MarketingState;
use kilat_core::adapter::memory::{MemoryAccountRepository, MemoryPostRepository};
use kilat_core::application::post_service::PostService;
use kilat_core::domain::article::{ArticlePart, ArticleWords};
use kilat_core::domain::carousel::CardWords;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::marketing::ProductDraft;
use kilat_core::domain::port::Result;
use kilat_core::domain::post::PostWords;
use kilat_core::domain::post_port::{PostWriting, SentenceProblem, WriteRequest};
use serde_json::{json, Value};

use super::account_world::{AccountWorld, Answer};
use super::build_marketing_state;

pub const COPIED_TEXT: &str = "Harbor Roast does it on Monday.";

#[derive(Default)]
pub struct FakeWriter {
    pub is_broken: AtomicBool,
    pub is_plain: AtomicBool,
    pub copies: AtomicUsize,
    pub requests: Mutex<Vec<WriteRequest>>,
    pub short_texts: Mutex<Vec<String>>,
}

impl FakeWriter {
    fn build_short(&self) -> PostWords {
        let next = self.short_texts.lock().unwrap().pop();
        PostWords {
            first_line: "Fresh beans.".to_string(),
            text: next.unwrap_or_else(|| "Ours do.".to_string()),
            last_line: String::new(),
        }
    }
}

#[async_trait]
impl PostWriting for FakeWriter {
    async fn write_post(&self, request: &WriteRequest) -> Result<PostWords> {
        self.requests.lock().unwrap().push(request.clone());
        if self.is_broken.load(Ordering::Relaxed) {
            return Err(DomainError::Upstream("no answer".into()));
        }
        if request.max_letters.is_some() {
            return Ok(self.build_short());
        }
        let copies = self.copies.load(Ordering::Relaxed);
        self.copies
            .store(copies.saturating_sub(1), Ordering::Relaxed);
        let line = request.is_line_change();
        let line = line.then(|| self.short_texts.lock().unwrap().pop());
        let text = if copies > 0 {
            COPIED_TEXT.to_string()
        } else {
            let is_plain = self.is_plain.load(Ordering::Relaxed);
            let text = ["Most bags do not say it. Ours do.", "Ours do."][usize::from(is_plain)];
            line.flatten().unwrap_or_else(|| text.to_string())
        };
        let change = request.change.as_ref();
        let wish = change.and_then(|(change, _)| change.wish.clone());
        Ok(PostWords {
            first_line: format!("Fresh beans, take {}", request.facts.product),
            text,
            last_line: wish.unwrap_or_else(|| "Try one bag".into()),
        })
    }

    async fn write_cards(&self, _: &WriteRequest, words: &PostWords) -> Result<Vec<CardWords>> {
        if self.is_broken.load(Ordering::Relaxed) {
            return Err(DomainError::Upstream("no answer".into()));
        }
        let card = |large: &str, small: &str| CardWords {
            large: large.to_string(),
            small: small.to_string(),
        };
        Ok(vec![
            card(&words.first_line, "Swipe"),
            card("Old beans taste flat", "Most bags do not say it"),
            card("Ours do", ""),
            card("Now only $3", ""),
            card("Look at the date", ""),
            card("Try one bag", "Then smell it"),
        ])
    }

    async fn write_article(&self, request: &WriteRequest) -> Result<ArticleWords> {
        self.requests.lock().unwrap().push(request.clone());
        if self.is_broken.load(Ordering::Relaxed) {
            return Err(DomainError::Upstream("no answer".into()));
        }
        let part = |heading: &str, text: &str| ArticlePart {
            heading: heading.to_string(),
            text: format!("{text}\n\n{}", "It is a good day for coffee. ".repeat(20)),
        };
        Ok(ArticleWords {
            title: request
                .question
                .clone()
                .unwrap_or_else(|| "How to read a bag".into()),
            parts: vec![
                part("", "Look at the day on the bag."),
                part("## What the day says", "Most bags do not say it. Ours do."),
                part("How we work", "We write the day by hand."),
            ],
        })
    }

    async fn list_problems(
        &self,
        _: &WriteRequest,
        sentences: &[String],
    ) -> Result<Vec<SentenceProblem>> {
        let rows = sentences.iter().enumerate();
        let found = rows.filter(|(_, text)| text.starts_with("Most bags"));
        let problems = found.map(|(position, _)| SentenceProblem {
            number: position + 1,
            true_sentence: "We write the day on each bag.".into(),
        });
        Ok(problems.collect())
    }
}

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
