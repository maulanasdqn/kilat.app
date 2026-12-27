#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::Method;
use common::yes_world::{YesWorld, EDITOR, OWNER};
use kilat_core::domain::mail_port::Mail;
use serde_json::{json, Value};

const GUEST: &str = "alex@example.com";

async fn remove_editor(team: &YesWorld) {
    let call = (Method::GET, "/account/team");
    let page = team.world.send(call, Value::Null).await.json;
    let people = page["people"].as_array().unwrap();
    let editor = people.iter().find(|person| person["email"] == EDITOR);
    let id = editor.unwrap()["id"].as_str().unwrap();
    let path = format!("/account/team/people/{id}");
    team.world.send((Method::DELETE, &path), Value::Null).await;
}

async fn send_guest_link(team: &YesWorld, mail: &Mail, (end, post): (&str, &Value)) -> Value {
    let code = mail.text.split("/yes?code=").nth(1).unwrap();
    let code = code.split_whitespace().next().unwrap();
    let body =
        json!({ "code": code, "id": post["id"], "key": post["yes_key"], "text": "No price" });
    let accounts = &team.world.accounts;
    accounts.send((Method::POST, end), None, body).await.json
}

async fn start_with_guest() -> (YesWorld, Value, Mail) {
    let team = YesWorld::build().await;
    let body = json!({ "email": GUEST });
    let call = (Method::POST, "/account/team/guests");
    team.world.send(call, body).await;
    let post = team.create_asked().await;
    let mails = team.send_mails(15).await;
    remove_editor(&team).await;
    let mail = mails.into_iter().find(|mail| mail.to == GUEST).unwrap();
    (team, post, mail)
}

#[tokio::test]
async fn send_note_to_owner() {
    let (team, post, mail) = start_with_guest().await;
    let page = send_guest_link(&team, &mail, ("/yes/open", &post)).await;
    let asked = &page["posts"][0];
    assert_eq!(
        (&asked["maker"], &asked["answer_to"]),
        (&Value::Null, &json!(OWNER))
    );
    assert_eq!(
        (&asked["is_own"], &asked["is_yours"]),
        (&json!(false), &json!(false))
    );
    let owned = team.list_asked().await["posts"][0].clone();
    assert_eq!(
        (&owned["is_own"], &owned["is_yours"]),
        (&json!(true), &json!(true))
    );
    let wish = send_guest_link(&team, &mail, ("/yes/wish", &post)).await;
    assert_eq!(wish["yes_step"], "change");
    let mails = team.send_mails(15).await;
    assert_eq!((mails.len(), mails[0].to.as_str()), (1, OWNER));
    assert!(mails[0].text.contains("\u{201c}No price\u{201d}"));
    assert!(mails[0].text.contains("is not in the team now"));
    let tasks = team.list_tasks(&team.world.cookie).await;
    assert_eq!(tasks, json!(["change"]));
}

#[tokio::test]
async fn send_yes_to_owner() {
    let (team, post, mail) = start_with_guest().await;
    let given = send_guest_link(&team, &mail, ("/yes/given", &post)).await;
    assert_eq!(given["yes_step"], "given");
    let mails = team.send_mails(15).await;
    assert_eq!((mails.len(), mails[0].to.as_str()), (1, OWNER));
    assert!(mails[0]
        .subject
        .contains("alex@example.com said yes to a post"));
}

#[tokio::test]
async fn hide_task_of_editor() {
    let team = YesWorld::build().await;
    let post = team.create_asked().await;
    team.send_wish(&post, "Say the price").await;
    let cookie = team.world.cookie.clone();
    assert_eq!(team.list_tasks(&cookie).await, json!([]));
    remove_editor(&team).await;
    assert_eq!(team.list_tasks(&cookie).await, json!(["change"]));
}
