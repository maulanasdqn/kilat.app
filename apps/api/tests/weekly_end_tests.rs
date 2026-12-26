#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::credit_world::CreditWorld;
use common::post_world::PostWorld;
use common::weekly_world::{
    build_confirmed, load_json, run_monday, save_weekly, wait_for_mail, WEEKLY,
};
use common::yes_world::{YesWorld, EDITOR, OWNER};
use kilat_core::domain::mail_port::Mail;
use serde_json::{json, Value};

fn list_weekly_mails(world: &PostWorld) -> Vec<Mail> {
    let mut mails = world.accounts.mailer.list_mails();
    mails.retain(|mail| {
        mail.text
            .contains("because kilat makes your posts each week")
    });
    mails
}

#[tokio::test]
async fn send_one_wait_mail() {
    let world = build_confirmed().await;
    save_weekly(&world, (1, json!(["instagram"]))).await;
    let batch = run_monday(&world, 0).await;
    let first = batch["rows"][0]["post_id"].as_str().unwrap();
    for week in 1..4 {
        run_monday(&world, week).await;
    }
    let mails = list_weekly_mails(&world);
    let mails: Vec<&Mail> = mails
        .iter()
        .filter(|mail| mail.subject.contains("still"))
        .collect();
    assert_eq!(mails.len(), 1);
    assert!(mails[0].subject.ends_with("your post still waits for you"));
    assert!(mails[0]
        .text
        .contains(&format!("?to=/create/posts/{first}")));
}

#[tokio::test]
async fn send_way_to_credits() {
    let world = CreditWorld::build(20).await;
    world.accept_email().await;
    let posts = &world.posts;
    save_weekly(posts, (2, json!(["instagram"]))).await;
    run_monday(posts, 0).await;
    run_monday(posts, 1).await;
    let mails = list_weekly_mails(posts);
    assert_eq!(mails.len(), 1);
    assert!(mails[0].subject.ends_with("kilat made no posts this week"));
    assert!(mails[0].text.contains("?to=/settings/credits/empty"));
    world.end_period();
    run_monday(posts, 2).await;
    let mails = list_weekly_mails(posts);
    assert_eq!(mails.len(), 2);
    assert!(mails[1].text.contains("Your trial is over"));
    assert!(mails[1].text.contains("?to=/settings/credits/plans"));
    let last = load_json(posts, WEEKLY).await["last"].clone();
    assert_eq!(last["reason"], "trial_over");
}

async fn hide_ideas(world: &PostWorld) {
    for _ in 0..20 {
        let page = load_json(world, "/plan/ideas").await;
        let ideas = page["ideas"].as_array().unwrap();
        for idea in ideas.iter().skip(1) {
            let path = format!("/plan/ideas/{}", idea["key"].as_str().unwrap());
            world.send((Method::DELETE, &path), Value::Null).await;
        }
        if ideas.len() < 2 {
            return;
        }
    }
    panic!("The ideas do not end.");
}

#[tokio::test]
async fn send_way_to_ideas() {
    let world = build_confirmed().await;
    save_weekly(&world, (2, json!(["instagram"]))).await;
    hide_ideas(&world).await;
    assert_eq!(load_json(&world, WEEKLY).await["ideas"], 1);
    let batch = run_monday(&world, 0).await;
    assert_eq!(batch["rows"].as_array().unwrap().len(), 1);
    let mail = wait_for_mail(&world, "your post is ready").await;
    assert!(mail.contains("kilat found 1 good idea this week, not 2"));
    assert!(mail.contains("Follow a brand:"), "{mail}");
    assert!(mail.contains("?to=/explorer/brands"));
}

#[tokio::test]
async fn move_weekly_to_owner() {
    let team = YesWorld::build().await;
    let world = &team.world;
    let body = json!({ "count": 1, "places": ["instagram"], "time_zone": "UTC" });
    let saved = team.send_editor((Method::PUT, WEEKLY), body).await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.json);
    let people = load_json(world, "/account/team").await["people"].clone();
    let rows = people.as_array().unwrap();
    let editor = rows.iter().find(|row| row["email"] == EDITOR).unwrap();
    let owner = rows.iter().find(|row| row["email"] == OWNER).unwrap();
    assert_eq!(
        (&editor["has_weekly"], &owner["has_weekly"]),
        (&json!(true), &json!(false))
    );
    let path = format!("/account/team/people/{}", editor["id"].as_str().unwrap());
    let removed = world
        .send((Method::DELETE, path.as_str()), Value::Null)
        .await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT);
    assert_eq!(load_json(world, WEEKLY).await["is_on"], true);
    run_monday(world, 0).await;
    run_monday(world, 1).await;
    let mails = list_weekly_mails(world);
    assert!(!mails.is_empty() && mails.iter().all(|mail| mail.to == OWNER));
}
