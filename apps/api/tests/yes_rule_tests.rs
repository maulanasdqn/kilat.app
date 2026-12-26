#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::account_world::Answer;
use common::yes_world::{build_path, YesWorld, EDITOR, OWNER};
use kilat_core::domain::mail_port::Mail;
use serde_json::{json, Value};

const GUEST: &str = "alex@example.com";
const GUESTS: &str = "/account/team/guests";

async fn add_guest(team: &YesWorld) -> String {
    let body = json!({ "email": GUEST });
    team.world.send((Method::POST, GUESTS), body).await;
    let id = load_team(team).await["guests"][0]["id"].clone();
    format!("{GUESTS}/{}", id.as_str().unwrap())
}

async fn load_team(team: &YesWorld) -> Value {
    let call = (Method::GET, "/account/team");
    team.world.send(call, Value::Null).await.json
}

async fn remove_editor(team: &YesWorld) {
    let id = load_team(team).await["people"][1]["id"].clone();
    let path = format!("/account/team/people/{}", id.as_str().unwrap());
    team.world.send((Method::DELETE, &path), Value::Null).await;
}

async fn send_guest_link(team: &YesWorld, mail: &Mail, (end, post): (&str, &Value)) -> Answer {
    let code = mail.text.split("/yes?code=").nth(1).unwrap();
    let code = code.split_whitespace().next().unwrap();
    let body =
        json!({ "code": code, "id": post["id"], "key": post["yes_key"], "text": "No price" });
    let accounts = &team.world.accounts;
    accounts.send((Method::POST, end), None, body).await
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

#[tokio::test]
async fn send_note_to_changer() {
    let team = YesWorld::build().await;
    let planned = create_own(&team).await;
    assert_eq!(planned["yes_step"], "free");
    let changed = team.write_words(&planned, "The editor writes.").await;
    assert_eq!(changed["yes_step"], "waits");
    let asked = team.list_asked().await["posts"][0].clone();
    assert_eq!(
        (&asked["planner"], &asked["maker"]),
        (&json!(OWNER), &json!(EDITOR))
    );
    assert_eq!(asked["is_yours"], true);
    let mails = team.send_mails(15).await;
    assert!(mails[0].text.contains("tess@example.com changed it for"));
    team.send_wish(&changed, "Say the price").await;
    let mails = team.send_mails(15).await;
    assert_eq!((mails.len(), mails[0].to.as_str()), (1, EDITOR));
    let changed = team.write_words(&planned, "We roast on Monday.").await;
    let given = team.save_yes(&changed).await.json;
    assert_eq!(given["plan"]["planned_by"], planned["plan"]["planned_by"]);
}

#[tokio::test]
async fn wait_with_older_posts() {
    let team = YesWorld::build().await;
    team.save_rule("nobody").await;
    let older = team.create_asked().await;
    assert_eq!(older["yes_step"], "free");
    create_own(&team).await;
    team.save_rule("team").await;
    let asked = team.list_asked().await;
    let ids = asked["posts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| &row["post"]["id"]);
    assert_eq!(ids.collect::<Vec<_>>(), [&older["id"]]);
    team.save_yes(&asked["posts"][0]["post"]).await;
    team.save_rule("team").await;
    assert_eq!(team.list_asked().await["posts"], json!([]));
}

#[tokio::test]
async fn wait_for_guest_yes() {
    let team = YesWorld::build().await;
    team.save_rule("nobody").await;
    remove_editor(&team).await;
    let older = create_own(&team).await;
    assert_eq!(older["yes_step"], "free");
    add_guest(&team).await;
    assert_eq!(load_team(&team).await["yes_rule"], "guest");
    let asked = team.list_asked().await;
    assert_eq!(asked["posts"][0]["post"]["id"], older["id"]);
    let mails = team.send_mails(15).await;
    let names: Vec<&str> = mails.iter().map(|mail| mail.to.as_str()).collect();
    assert_eq!(names, [GUEST]);
    let cookie = &team.world.cookie;
    assert_eq!(team.list_tasks(cookie).await, json!([]));
    let post = &asked["posts"][0]["post"];
    let wish = send_guest_link(&team, &mails[0], ("/yes/wish", post)).await;
    assert_eq!(wish.json["yes_step"], "change");
    assert_eq!(team.list_tasks(cookie).await, json!(["change"]));
    let mails = team.send_mails(15).await;
    assert_eq!((mails.len(), mails[0].to.as_str()), (1, OWNER));
    assert!(mails[0]
        .subject
        .contains("alex@example.com asks for a change"));
}

#[tokio::test]
async fn open_post_without_yes() {
    let team = YesWorld::build().await;
    add_guest(&team).await;
    assert_eq!(load_team(&team).await["yes_rule"], "team");
    let own = create_own(&team).await;
    assert_eq!(own["yes_step"], "free");
    let saved = team.save_rule("guest").await;
    assert_eq!(saved.status, StatusCode::NO_CONTENT);
    let path = build_path(&own, "free");
    let refused = team.send_editor((Method::POST, &path), json!({})).await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN);
    let opened = team.world.send((Method::POST, &path), json!({})).await;
    assert_eq!(opened.json["yes_step"], "free");
    let plan = json!({ "places": ["instagram", "facebook"], "time_zone": "UTC" });
    let moved = team.world.update_post(&own, ("plan", plan)).await;
    assert_eq!(moved.json["yes_step"], "free");
    let asked = team.create_asked().await;
    assert_eq!(asked["yes_step"], "waits");
    let removed = add_guest(&team).await;
    team.world
        .send((Method::DELETE, &removed), Value::Null)
        .await;
    assert_eq!(load_team(&team).await["yes_rule"], "team");
    let refused = team.save_rule("guest").await;
    assert_eq!(refused.status, StatusCode::BAD_REQUEST);
    let tasks = team.list_tasks(&team.world.cookie).await;
    assert_eq!(tasks, json!(["yes"]));
}

#[tokio::test]
async fn send_changed_post_again() {
    let team = YesWorld::build().await;
    add_guest(&team).await;
    team.save_rule("guest").await;
    let own = create_own(&team).await;
    assert_eq!(own["yes_step"], "waits");
    let mails = team.send_mails(15).await;
    let given = send_guest_link(&team, &mails[0], ("/yes/given", &own)).await;
    assert_eq!(given.json["yes_step"], "given");
    let path = build_path(&own, "words");
    let words = json!({ "first_line": "Other beans.", "text": "Ours do.", "last_line": "" });
    let changed = team.world.send((Method::PUT, &path), words).await.json;
    assert_eq!(changed["yes_step"], "waits");
    team.save_rule("team").await;
    assert_eq!(team.list_asked().await["posts"], json!([]));
}
