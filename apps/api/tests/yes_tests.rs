#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use chrono::{Duration, Utc};
use common::yes_world::{build_path, YesWorld, EDITOR, OWNER, RULE};
use kilat_core::domain::post::Post;
use kilat_core::domain::post_port::PostRepository;
use serde_json::{json, Value};

#[tokio::test]
async fn stop_post_of_editor() {
    let team = YesWorld::build().await;
    let post = team.create_asked().await;
    assert_eq!(post["yes_step"], "waits");
    let account = team
        .send_editor((Method::GET, "/account"), Value::Null)
        .await;
    assert_eq!(account.json["post_right"], "after_yes");
    let posted = json!({ "place": "instagram" });
    for (end, body) in [
        ("posted", posted.clone()),
        ("mail", Value::Null),
        ("used", Value::Null),
    ] {
        let path = build_path(&post, end);
        let answer = team.send_editor((Method::POST, path.as_str()), body).await;
        assert_eq!(answer.status, StatusCode::CONFLICT, "{end} is open");
    }
    let path = build_path(&post, "yes");
    let body = json!({ "key": post["yes_key"] });
    let answer = team.send_editor((Method::PUT, path.as_str()), body).await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
    let asked = team.list_asked().await;
    assert_eq!(asked["posts"][0]["planner"], EDITOR);
    assert_eq!(asked["owner"], OWNER);
    let answer = team.save_yes(&post).await;
    assert_eq!(answer.json["yes_step"], "given");
    assert_eq!(team.list_asked().await["posts"], json!([]));
    let path = build_path(&post, "posted");
    let answer = team
        .send_editor((Method::POST, path.as_str()), posted)
        .await;
    assert_eq!(answer.status, StatusCode::OK);
}

#[tokio::test]
async fn wait_after_change() {
    let team = YesWorld::build().await;
    let post = team.create_asked().await;
    team.save_yes(&post).await;
    let changed = team.write_words(&post, "Fresh beans on Monday.").await;
    assert_eq!(changed["yes_step"], "waits");
    assert_eq!(team.save_yes(&post).await.status, StatusCode::CONFLICT);
    assert_eq!(team.save_yes(&changed).await.json["yes_step"], "given");
    let path = build_path(&post, "plan");
    let day = Utc::now().date_naive() + Duration::days(3);
    let mut plan = json!({ "time": { "kind": "at", "date": day, "time": "18:00" } });
    let moved = team
        .send_editor((Method::POST, path.as_str()), plan.clone())
        .await
        .json;
    assert_eq!(moved["yes_step"], "given");
    plan["places"] = json!(["instagram", "x"]);
    let wider = team
        .send_editor((Method::POST, path.as_str()), plan)
        .await
        .json;
    assert_eq!(wider["yes_step"], "waits");
}

#[tokio::test]
async fn open_post_of_owner() {
    let team = YesWorld::build().await;
    let post = team.create_asked().await;
    team.save_yes(&post).await;
    let path = build_path(&post, "words");
    let words = json!({ "first_line": "New.", "text": "Ours do.", "last_line": "" });
    let answer = team.world.send((Method::PUT, path.as_str()), words).await;
    assert_eq!(answer.json["yes_step"], "free");
    let changed = team.write_words(&post, "The editor writes.").await;
    assert_eq!(changed["yes_step"], "waits");
}

#[tokio::test]
async fn send_note_to_editor() {
    let team = YesWorld::build().await;
    let post = team.create_asked().await;
    let empty = team.send_wish(&post, "  ").await;
    assert_eq!(empty.status, StatusCode::BAD_REQUEST);
    let answer = team.send_wish(&post, "Take out the price").await.json;
    assert_eq!(answer["yes_step"], "change");
    assert_eq!(answer["plan"]["yes"]["wish"]["text"], "Take out the price");
    assert_eq!(team.list_tasks(&team.editor).await, json!(["change"]));
    assert_eq!(team.list_tasks(&team.world.cookie).await, json!([]));
    let mails = team.send_mails(15).await;
    assert_eq!((mails.len(), mails[0].to.as_str()), (1, EDITOR));
    assert!(mails[0].text.contains("“Take out the price”"));
    let changed = team.write_words(&post, "No price.").await;
    assert_eq!(changed["yes_step"], "waits");
    assert_eq!(team.list_tasks(&team.world.cookie).await, json!(["yes"]));
}

#[tokio::test]
async fn send_mail_for_posts() {
    let team = YesWorld::build().await;
    let posts = [team.create_asked().await, team.create_asked().await];
    assert!(team.send_mails(5).await.is_empty());
    let mails = team.send_mails(15).await;
    assert_eq!((mails.len(), mails[0].to.as_str()), (1, OWNER));
    assert!(mails[0].subject.ends_with("can these 2 posts go out?"));
    for mail in team.send_daily().await {
        assert!(!mail.text.contains("/publish/yes"));
    }
    assert!(team.send_mails(30).await.is_empty());
    let mut soon: Post = serde_json::from_value(posts[0].clone()).unwrap();
    soon.plan.as_mut().unwrap().goes_out_at = Utc::now() + Duration::hours(2);
    team.world.posts.save_post(&soon).await.unwrap();
    let mails = team.send_mails(0).await;
    assert_eq!(mails.len(), 1);
    assert!(mails[0].subject.contains("still waits for your yes"));
    assert!(team.send_mails(1).await.is_empty());
    team.save_yes(&posts[1]).await;
    let mails = team.send_mails(15).await;
    assert_eq!((mails.len(), mails[0].to.as_str()), (1, EDITOR));
    assert!(mails[0].text.contains("said yes to your post"));
}

#[tokio::test]
async fn show_post_without_yes() {
    let team = YesWorld::build().await;
    let post = team.create_asked().await;
    let mut late: Post = serde_json::from_value(post.clone()).unwrap();
    late.plan.as_mut().unwrap().goes_out_at = Utc::now() - Duration::hours(1);
    team.world.posts.save_post(&late).await.unwrap();
    assert_eq!(team.save_yes(&post).await.status, StatusCode::CONFLICT);
    let week = team
        .world
        .send((Method::GET, "/plan"), Value::Null)
        .await
        .json;
    assert_eq!(week["missed"][0]["id"], post["id"]);
    assert_eq!(week["due"], json!([]));
    assert_eq!(team.list_tasks(&team.editor).await, json!(["missed"]));
}

#[tokio::test]
async fn open_posts_after_rule() {
    let team = YesWorld::build().await;
    let post = team.create_asked().await;
    let body = json!({ "rule": "nobody" });
    let answer = team.send_editor((Method::PUT, RULE), body).await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
    assert_eq!(
        team.save_rule("nobody").await.status,
        StatusCode::NO_CONTENT
    );
    let path = build_path(&post, "words");
    let path = path.trim_end_matches("/words");
    let found = team
        .send_editor((Method::GET, path), Value::Null)
        .await
        .json;
    assert_eq!(found["yes_step"], "free");
}
