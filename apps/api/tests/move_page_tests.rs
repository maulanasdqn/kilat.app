#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use chrono::{Duration, Utc};
use common::credit_world::CreditWorld;
use common::post_world::PostWorld;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_port::PostRepository;
use serde_json::{json, Value};
use uuid::Uuid;

async fn save_planned(world: &PostWorld, hours: i64) -> Value {
    let mut post = world.create_post(json!({ "idea": "Fresh beans" })).await;
    post["plan"] = json!({
        "places": ["linkedin"], "goes_out_at": Utc::now() + Duration::hours(hours),
        "time_zone": "Europe/Berlin", "planned_by": null, "can_remind": true, "is_half_day": false,
    });
    let row: Post = serde_json::from_value(post.clone()).unwrap();
    world.posts.save_post(&row).await.unwrap();
    post["id"].clone()
}

async fn find_workspace_id(world: &PostWorld) -> Uuid {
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

fn save_move_sheet(world: &PostWorld, workspace_id: Uuid) {
    let numbers = json!({ "people": 1, "drafts": 12, "files": 48, "planned_posts": 3, "plans": 1 });
    let sheet = json!({
        "before": numbers, "after": numbers, "waiting": { "own_channels": 1, "undated_drafts": 1, "undated_draft": "0f2c5a34-5d5a-4a3e-9f0e-0d9b8b1c0001" },
    });
    let sheet = serde_json::from_value(sheet).unwrap();
    world.accounts.moves.save_sheet(workspace_id, sheet);
}

#[tokio::test]
async fn show_move_to_person() {
    let world = PostWorld::build().await;
    let read = |method: Method, path: &'static str| world.send((method, path), Value::Null);
    assert_eq!(
        read(Method::GET, "/account").await.json["move_visit"],
        Value::Null
    );
    assert_eq!(
        read(Method::GET, "/move").await.status,
        StatusCode::NOT_FOUND
    );
    let workspace_id = find_workspace_id(&world).await;
    save_planned(&world, -2).await;
    save_planned(&world, 30).await;
    let next = save_planned(&world, 5).await;
    save_move_sheet(&world, workspace_id);
    assert_eq!(
        read(Method::GET, "/account").await.json["move_visit"],
        "new"
    );
    let view = read(Method::GET, "/move").await.json;
    assert_eq!(view["after"]["drafts"], 12, "{view}");
    assert_eq!(view["undated_drafts"], 1);
    assert_eq!(
        view["undated_draft"],
        "0f2c5a34-5d5a-4a3e-9f0e-0d9b8b1c0001"
    );
    assert_eq!(
        (&view["has_new_way"], &view["has_bill"]),
        (&json!(true), &json!(true))
    );
    assert_eq!(view["next_post"]["id"], next);
    assert_eq!(view["support_email"], "help@example.com");
    let seen = read(Method::POST, "/move/seen").await;
    assert_eq!(seen.status, StatusCode::NO_CONTENT);
    assert_eq!(
        read(Method::GET, "/account").await.json["move_visit"],
        "seen"
    );
    assert_eq!(read(Method::GET, "/move").await.status, StatusCode::OK);
}

#[tokio::test]
async fn hide_credits_of_trial() {
    let world = CreditWorld::build(230).await;
    world.load("/credits").await;
    let workspace_id = world.find_workspace();
    let numbers = json!({ "people": 1, "drafts": 2, "files": 1, "planned_posts": 0, "credits": 120, "plans": 0 });
    let sheet = json!({ "before": numbers, "after": numbers, "waiting": {} });
    let sheet = serde_json::from_value(sheet).unwrap();
    world.posts.accounts.moves.save_sheet(workspace_id, sheet);
    let view = world.load("/move").await;
    assert_eq!(view["after"]["credits"], 120, "{view}");
    world.end_period();
    let view = world.load("/move").await;
    assert_eq!(view["after"]["credits"], 0, "{view}");
    assert_eq!(view["before"]["credits"], 0);
}
