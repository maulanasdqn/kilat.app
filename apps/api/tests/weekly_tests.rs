#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::credit_world::CreditWorld;
use common::post_world::PostWorld;
use common::weekly_world::{
    build_confirmed, find_monday, load_json, run_monday, save_weekly, wait_for_mail, WEEKLY,
};
use serde_json::{json, Value};

#[tokio::test]
async fn write_posts_each_monday() {
    let world = build_confirmed().await;
    let view = load_json(&world, WEEKLY).await;
    assert_eq!((&view["is_on"], &view["count"]), (&json!(false), &json!(3)));
    assert_eq!(run_monday(&world, 0).await, Value::Null);
    let (status, view) = save_weekly(&world, (1, json!(["tiktok"]))).await;
    assert_eq!(status, StatusCode::OK, "{view}");
    assert_eq!(view["is_on"], true);
    assert_eq!(view["next"]["date"], json!(find_monday(0).date_naive()));
    let batch = run_monday(&world, 0).await;
    assert_eq!(
        (&batch["ready"], batch["rows"].as_array().unwrap().len()),
        (&json!(1), 1)
    );
    let mail = wait_for_mail(&world, "ready").await;
    assert!(mail.contains("your post is ready"), "{mail}");
    assert!(mail.contains("because kilat makes your posts each week"));
    let review = load_json(&world, "/posts/review?time_zone=UTC").await;
    assert_eq!(review["places"], json!(["tiktok"]));
    let planned = &review["posts"][0]["plan"];
    assert_eq!(*planned, Value::Null);
    run_monday(&world, 0).await;
    assert_eq!(world.writer.requests.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn wait_for_old_posts() {
    let world = build_confirmed().await;
    save_weekly(&world, (1, json!(["instagram"]))).await;
    run_monday(&world, 0).await;
    run_monday(&world, 1).await;
    assert_eq!(world.writer.requests.lock().unwrap().len(), 1);
    let last = load_json(&world, WEEKLY).await["last"].clone();
    assert_eq!(
        (&last["made"], &last["reason"]),
        (&json!(0), &json!("waiting"))
    );
}

#[tokio::test]
async fn write_nothing_after_stop() {
    let world = build_confirmed().await;
    save_weekly(&world, (2, json!(["instagram"]))).await;
    let stop = world.send((Method::DELETE, WEEKLY), Value::Null).await;
    assert_eq!(stop.status, StatusCode::NO_CONTENT);
    assert_eq!(load_json(&world, WEEKLY).await["is_on"], false);
    assert_eq!(run_monday(&world, 0).await, Value::Null);
    assert!(world.writer.requests.lock().unwrap().is_empty());
}

#[tokio::test]
async fn reject_wrong_start() {
    let world = PostWorld::build().await;
    let (status, _) = save_weekly(&world, (3, json!(["instagram"]))).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let world = build_confirmed().await;
    for (count, places) in [(0, json!(["x"])), (5, json!(["x"])), (3, json!([]))] {
        let (status, _) = save_weekly(&world, (count, places)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }
    let (status, _) = save_weekly(&world, (3, json!(["wordpress"]))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn write_fewer_posts() {
    let world = CreditWorld::build(100).await;
    world.accept_email().await;
    let posts = &world.posts;
    let (_, view) = save_weekly(posts, (2, json!(["instagram"]))).await;
    assert_eq!(
        (&view["post_credits"], &view["posts_left"]),
        (&json!(74), &json!(1))
    );
    let batch = run_monday(posts, 0).await;
    assert_eq!(batch["rows"].as_array().unwrap().len(), 2);
    assert_eq!(batch["rows"][1]["state"], "waiting");
    let last = load_json(posts, WEEKLY).await["last"].clone();
    assert_eq!(
        (&last["made"], &last["reason"]),
        (&json!(1), &json!("credits"))
    );
    let mail = wait_for_mail(posts, "ready").await;
    assert!(mail.contains("1 post waits for credits"), "{mail}");
    assert_eq!(world.load("/credits").await["credits_left"], 26);
}
