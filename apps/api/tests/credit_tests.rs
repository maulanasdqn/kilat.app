#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use axum::http::{Method, StatusCode};
use common::build_marketing_state;
use common::post_world::PostWorld;
use kilat_api::http::marketing::credits::CreditSetup;
use kilat_core::adapter::memory::MemoryCreditRepository;
use kilat_core::domain::credit::CreditRules;
use serde_json::{json, Value};

const PLAN: &str = "/credits";

struct CreditWorld {
    posts: PostWorld,
    credits: Arc<MemoryCreditRepository>,
}

impl CreditWorld {
    async fn build(trial_credits: i64) -> Self {
        let credits = Arc::new(MemoryCreditRepository::default());
        let mut marketing = build_marketing_state();
        marketing.posts.monthly_total = 40;
        marketing.posts.monthly_posts = 20;
        marketing.credits = Some(CreditSetup {
            repository: credits.clone(),
            rules: CreditRules {
                post: 74,
                video: 297,
                trial_days: 14,
                trial_credits,
            },
        });
        let posts = PostWorld::build_from(marketing).await;
        Self { posts, credits }
    }

    async fn load(&self, path: &str) -> Value {
        let answer = self.posts.send((Method::GET, path), Value::Null).await;
        assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
        answer.json
    }

    async fn wait_for_credits(&self, left: i64) -> Value {
        for _ in 0..200 {
            let plan = self.load(PLAN).await;
            if plan["credits_left"] == left {
                return plan;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("The credits did not reach {left}.");
    }

    fn end_period(&self) {
        let mut periods = self.credits.periods.lock().unwrap();
        for period in periods.values_mut() {
            period.ends_at = period.starts_at;
        }
    }
}

fn build_idea() -> Value {
    json!({ "idea": "Our house blend is fresh" })
}

#[tokio::test]
async fn take_credits_for_post() {
    let world = CreditWorld::build(150).await;
    let plan = world.load(PLAN).await;
    assert_eq!(plan["plan"], "trial");
    assert_eq!(plan["posts_left"], 2);
    assert_eq!(plan["work"], json!([]));
    let post = world.posts.create_post(build_idea()).await;
    let plan = world.wait_for_credits(76).await;
    let work = json!([{ "work": "post", "count": 1, "credits": 74 }]);
    assert_eq!(plan["work"], work);
    let change = ("changes", json!({ "change": "shorter" }));
    let answer = world.posts.update_post(&post, change).await;
    assert_eq!(answer.status, StatusCode::OK);
    world
        .posts
        .wait_for_post(post["id"].as_str().unwrap())
        .await;
    let allowance = world.load("/posts/allowance").await;
    assert_eq!(allowance["credits"], json!({ "post": 74, "left": 76 }));
    assert_eq!(allowance["posts_left"], 1);
}

#[tokio::test]
async fn stop_without_enough_credits() {
    let world = CreditWorld::build(100).await;
    world.posts.create_post(build_idea()).await;
    let answer = world.posts.send((Method::POST, "/posts"), build_idea());
    let answer = answer.await;
    assert_eq!(answer.status, StatusCode::PAYMENT_REQUIRED);
    let line = "This needs 74 credits. You have 26.";
    assert_eq!(answer.json["error"], line);
    let list = world.load("/posts").await;
    assert_eq!(list.as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn restore_credits_after_failure() {
    let world = CreditWorld::build(100).await;
    world.posts.writer.is_broken.store(true, Ordering::Relaxed);
    let failed = world.posts.create_post(build_idea()).await;
    assert_eq!(failed["state"], "failed");
    let plan = world.wait_for_credits(100).await;
    assert_eq!(plan["work"], json!([]));
    world.posts.writer.is_broken.store(false, Ordering::Relaxed);
    let again = ("changes", json!({ "change": "again" }));
    let answer = world.posts.update_post(&failed, again).await;
    assert_eq!(answer.status, StatusCode::OK);
    world.wait_for_credits(26).await;
}

#[tokio::test]
async fn open_work_after_trial() {
    let world = CreditWorld::build(500).await;
    let post = world.posts.create_post(build_idea()).await;
    world.wait_for_credits(426).await;
    world.end_period();
    let plan = world.load(PLAN).await;
    assert_eq!(
        (&plan["is_over"], &plan["posts_left"]),
        (&json!(true), &json!(0))
    );
    let answer = world.posts.send((Method::POST, "/posts"), build_idea());
    let answer = answer.await;
    assert_eq!(answer.status, StatusCode::PAYMENT_REQUIRED);
    let line = "Your trial ended. Your work is still here.";
    assert_eq!(answer.json["error"], line);
    let path = format!("/posts/{}", post["id"].as_str().unwrap());
    let same = world.load(&path).await;
    assert_eq!(same["words"], post["words"]);
}

#[tokio::test]
async fn hide_plan_when_closed() {
    let world = PostWorld::build().await;
    let answer = world.send((Method::GET, PLAN), Value::Null).await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
    let allowance = world.send((Method::GET, "/posts/allowance"), Value::Null);
    assert_eq!(allowance.await.json["credits"], Value::Null);
}
