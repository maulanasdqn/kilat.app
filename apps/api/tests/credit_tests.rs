#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use std::sync::atomic::Ordering;

use axum::http::{Method, StatusCode};
use common::credit_world::{CreditWorld, PLAN};
use common::post_world::PostWorld;
use serde_json::{json, Value};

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
    let line = json!({ "post": 74, "left": 76, "can_pay": true, "stop": null, "free_posts": 1, "carousel": 74, "article": 148 });
    assert_eq!(allowance["credits"], line);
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
    let wait = world.load("/plan/ideas").await["wait"].clone();
    let work = json!([{ "work": "post", "count": 1, "credits": 74 }]);
    assert_eq!((&wait["stop"], &wait["work"]), (&json!("credits"), &work));
    let next = (&wait["opens_at"], &wait["has_bigger_plan"]);
    assert_eq!(next, (&Value::Null, &json!(true)));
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

#[tokio::test]
async fn stop_post_without_email() {
    let world = CreditWorld::build(500).await;
    let page = world.load("/plan/ideas").await;
    assert_eq!(
        (&page["posts_left"], &page["needs_email"]),
        (&json!(2), &json!(true))
    );
    for left in [426, 352] {
        world.posts.create_post(build_idea()).await;
        world.wait_for_credits(left).await;
    }
    let allowance = world.load("/posts/allowance").await;
    assert_eq!(allowance["credits"]["stop"], "email");
    assert_eq!(world.load("/plan/ideas").await["posts_left"], 0);
    let call = (Method::POST, "/posts");
    let refused = world.posts.send(call.clone(), build_idea()).await;
    assert_eq!(refused.status, StatusCode::PAYMENT_REQUIRED);
    world.accept_email().await;
    let allowance = world.load("/posts/allowance").await;
    assert_eq!(allowance["credits"]["stop"], Value::Null);
    let page = world.load("/plan/ideas").await;
    assert_eq!(
        (&page["posts_left"], &page["needs_email"]),
        (&json!(4), &json!(false))
    );
    let answer = world.posts.send(call, build_idea()).await;
    assert_eq!(answer.status, StatusCode::CREATED);
    world.end_period();
    let allowance = world.load("/posts/allowance").await;
    assert_eq!(allowance["credits"]["stop"], "trial_over");
}
