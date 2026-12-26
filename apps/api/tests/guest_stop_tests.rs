#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::yes_world::{build_path, YesWorld, OWNER};
use kilat_core::domain::mail_port::Mail;
use serde_json::{json, Value};

async fn add_guest(team: &YesWorld, email: &str) {
    let call = (Method::POST, "/account/team/guests");
    let saved = team.world.send(call, json!({ "email": email })).await;
    assert_eq!(saved.status, StatusCode::CREATED);
}

async fn create_own(team: &YesWorld) -> Value {
    let world = &team.world;
    let post = world.create_post(json!({ "idea": "Own beans" })).await;
    let path = build_path(&post, "words");
    let words = json!({ "first_line": "Own beans.", "text": "Ours do.", "last_line": "" });
    world.send((Method::PUT, path.as_str()), words).await;
    let plan =
        json!({ "places": ["instagram"], "time_zone": "UTC", "time": { "kind": "tomorrow" } });
    world.update_post(&post, ("plan", plan)).await.json
}

fn list_mails(team: &YesWorld) -> Vec<Mail> {
    team.world.accounts.mailer.list_mails()
}

async fn send_stop(team: &YesWorld, email: &str) -> Vec<Mail> {
    let mails = list_mails(team);
    let mail = mails.iter().rev().find(|mail| mail.to == email).unwrap();
    let code = mail.text.split("/yes?code=").nth(1).unwrap();
    let code = code.split_whitespace().next().unwrap();
    let path = format!("/yes/stop?code={code}");
    let accounts = &team.world.accounts;
    let answer = accounts.send((Method::POST, &path), None, json!({})).await;
    assert_eq!(answer.status, StatusCode::NO_CONTENT);
    list_mails(team).split_off(mails.len())
}

#[tokio::test]
async fn send_stop_to_owner() {
    let team = YesWorld::build().await;
    for email in ["alex@example.com", "ben@example.com"] {
        add_guest(&team, email).await;
    }
    team.save_rule("guest").await;
    create_own(&team).await;
    team.send_mails(15).await;
    assert!(send_stop(&team, "alex@example.com").await.is_empty());
    let mails = send_stop(&team, "ben@example.com").await;
    assert_eq!((mails.len(), mails[0].to.as_str()), (1, OWNER));
    assert!(mails[0]
        .subject
        .ends_with("ben@example.com stopped the emails"));
    assert!(mails[0].text.contains("1 post waits for your yes now"));
    assert!(send_stop(&team, "ben@example.com").await.is_empty());
    let row = team.list_asked().await["posts"][0].clone();
    assert_eq!(
        (&row["is_own"], &row["is_yours"]),
        (&json!(true), &json!(true))
    );
}
