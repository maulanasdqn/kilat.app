#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::account_world::Answer;
use common::yes_world::{YesWorld, EDITOR, OWNER};
use kilat_core::domain::mail_port::Mail;
use serde_json::{json, Value};

const GUEST: &str = "alex@example.com";
const GUESTS: &str = "/account/team/guests";
const OPEN: &str = "/yes/open";
const GIVEN: &str = "/yes/given";

fn read_code(mail: &Mail) -> String {
    let start = mail.text.split("/yes?code=").nth(1).unwrap();
    start.split_whitespace().next().unwrap().to_string()
}

async fn add_guest(team: &YesWorld) -> Answer {
    let body = json!({ "email": GUEST });
    team.world.send((Method::POST, GUESTS), body).await
}

async fn find_guest(team: &YesWorld) -> Value {
    let call = (Method::GET, "/account/team");
    let answer = team.world.send(call, Value::Null).await;
    answer.json["guests"][0].clone()
}

async fn send_link(team: &YesWorld, path: &str, body: Value) -> Answer {
    let accounts = &team.world.accounts;
    accounts.send((Method::POST, path), None, body).await
}

async fn load_code(team: &YesWorld, to: &str) -> String {
    let mails = team.send_mails(15).await;
    read_code(mails.iter().find(|mail| mail.to == to).unwrap())
}

#[tokio::test]
async fn save_yes_of_guest() {
    let team = YesWorld::build().await;
    assert_eq!(add_guest(&team).await.status, StatusCode::CREATED);
    let post = team.create_asked().await;
    let mails = team.send_mails(15).await;
    let names: Vec<&str> = mails.iter().map(|mail| mail.to.as_str()).collect();
    assert_eq!(names, [GUEST, OWNER]);
    assert!(mails[0].text.contains("You need no account"));
    let code = read_code(&mails[0]);
    let found = send_link(&team, OPEN, json!({ "code": code })).await.json;
    assert_eq!(found["posts"][0]["post"]["id"], post["id"]);
    assert_eq!(found["posts"][0]["planner"], EDITOR);
    let mut body = json!({ "code": code, "id": post["id"], "key": post["yes_key"] });
    let given = send_link(&team, GIVEN, body.clone()).await.json;
    assert_eq!(
        (&given["yes_step"], &given["plan"]["yes"]["by"]),
        (&json!("given"), &json!(GUEST))
    );
    let mails = team.send_mails(15).await;
    assert!(mails[0].subject.contains("alex@example.com said yes"));
    let back = send_link(&team, "/yes/back", body.clone()).await.json;
    assert_eq!(back["yes_step"], "waits");
    body["text"] = json!("Take out the price");
    let wish = send_link(&team, "/yes/wish", body).await.json;
    assert_eq!(wish["plan"]["yes"]["wish"]["text"], "Take out the price");
}

#[tokio::test]
async fn stop_link_after_removal() {
    let team = YesWorld::build().await;
    add_guest(&team).await;
    team.create_asked().await;
    let code = load_code(&team, GUEST).await;
    let guest = find_guest(&team).await;
    let path = format!("{GUESTS}/{}", guest["id"].as_str().unwrap());
    let refused = team.send_editor((Method::DELETE, &path), Value::Null).await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN);
    let removed = team.world.send((Method::DELETE, &path), Value::Null).await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT);
    let answer = send_link(&team, OPEN, json!({ "code": code })).await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn stop_mails_of_guest() {
    let team = YesWorld::build().await;
    add_guest(&team).await;
    team.create_asked().await;
    let code = load_code(&team, GUEST).await;
    let stop = format!("/yes/stop?code={code}");
    let answer = send_link(&team, &stop, json!({})).await;
    assert_eq!(answer.status, StatusCode::NO_CONTENT);
    assert_eq!(find_guest(&team).await["is_stopped"], true);
    let last = team.world.accounts.mailer.list_mails().pop().unwrap();
    assert!(!last.subject.contains("stopped"), "{}", last.subject);
    team.create_asked().await;
    let mails = team.send_mails(15).await;
    assert_eq!((mails.len(), mails[0].to.as_str()), (1, OWNER));
}

#[tokio::test]
async fn open_link_of_owner() {
    let team = YesWorld::build().await;
    let post = team.create_asked().await;
    let code = load_code(&team, OWNER).await;
    let other = json!({ "code": "wrong", "id": post["id"], "key": post["yes_key"] });
    let answer = send_link(&team, GIVEN, other).await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
    let body = json!({ "code": code, "id": post["id"], "key": post["yes_key"] });
    let given = send_link(&team, GIVEN, body.clone()).await.json;
    assert_eq!(
        (&given["yes_step"], &given["plan"]["yes"]["by"]),
        (&json!("given"), &Value::Null)
    );
    for path in ["/yes/price", "/yes/video"] {
        let answer = send_link(&team, path, body.clone()).await;
        assert_eq!(answer.status, StatusCode::NOT_FOUND, "{path}");
    }
}

#[tokio::test]
async fn send_open_posts_first() {
    let team = YesWorld::build().await;
    team.create_asked().await;
    team.send_mails(15).await;
    let count = team.world.accounts.mailer.list_mails().len();
    add_guest(&team).await;
    let mails = team.world.accounts.mailer.list_mails().split_off(count);
    assert_eq!((mails.len(), mails[0].to.as_str()), (1, GUEST));
    assert_eq!(add_guest(&team).await.status, StatusCode::BAD_REQUEST);
    let invite = json!({ "email": GUEST });
    let path = "/account/team/invites";
    let answer = team.world.send((Method::POST, path), invite).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
}
