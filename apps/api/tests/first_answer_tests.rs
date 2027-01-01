#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use chrono::{Duration, Utc};
use common::account_world::Answer;
use common::yes_world::{build_path, YesWorld, EDITOR, OWNER};
use kilat_core::domain::post::Post;
use kilat_core::domain::post_port::PostRepository;
use serde_json::{json, Value};

const GUEST: &str = "alex@example.com";
const NOTE: &str = "Wrong picture, please wait";

struct FirstWorld {
    team: YesWorld,
    code: String,
    post: Value,
}

impl FirstWorld {
    async fn build() -> Self {
        let team = YesWorld::build().await;
        let guest = json!({ "email": GUEST });
        let path = "/account/team/guests";
        team.world.send((Method::POST, path), guest).await;
        let post = team.create_asked().await;
        let mails = team.send_mails(15).await;
        let mail = mails.iter().find(|mail| mail.to == GUEST).unwrap();
        let code = mail.text.split("/yes?code=").nth(1).unwrap();
        let code = code.split_whitespace().next().unwrap().to_string();
        Self { team, code, post }
    }

    async fn send_link(&self, end: &str, text: Option<&str>) -> Answer {
        let mut body = json!({ "code": self.code, "id": self.post["id"] });
        if end != "post" {
            body["key"] = self.post["yes_key"].clone();
        }
        if let Some(text) = text {
            body["text"] = json!(text);
        }
        let accounts = &self.team.world.accounts;
        let path = format!("/yes/{end}");
        accounts.send((Method::POST, &path), None, body).await
    }

    async fn load_post(&self) -> Value {
        let path = format!("/posts/{}", self.post["id"].as_str().unwrap());
        let answer = self.team.world.send((Method::GET, &path), Value::Null);
        answer.await.json
    }

    async fn end_day(&self) {
        let posts = &self.team.world.posts;
        let mut post: Post = serde_json::from_value(self.post.clone()).unwrap();
        post.plan.as_mut().unwrap().goes_out_at = Utc::now() - Duration::hours(1);
        posts.save_post(&post).await.unwrap();
    }
}

#[tokio::test]
async fn save_note_of_owner() {
    let first = FirstWorld::build().await;
    let sent = first.team.send_wish(&first.post, NOTE).await;
    assert_eq!(sent.status, StatusCode::OK);
    let late = first.send_link("given", None).await;
    assert_eq!(late.status, StatusCode::CONFLICT);
    let other = first.send_link("wish", Some("No price")).await;
    assert_eq!(other.status, StatusCode::CONFLICT);
    let post = first.load_post().await;
    assert_eq!(post["yes_step"], "change");
    assert_eq!(post["plan"]["yes"]["wish"]["text"], NOTE);
    let found = first.send_link("post", None).await.json;
    assert_eq!(found["person"], OWNER);
    assert_eq!(found["is_own"], false);
    assert_eq!(found["asked"]["post"]["yes_step"], "change");
    assert!(!found.to_string().contains(NOTE));
    let again = first.team.save_yes(&first.post).await;
    assert_eq!(again.status, StatusCode::OK);
}

#[tokio::test]
async fn save_answer_of_guest() {
    let first = FirstWorld::build().await;
    first.send_link("wish", Some(NOTE)).await;
    let late = first.team.save_yes(&first.post).await;
    assert_eq!(late.status, StatusCode::CONFLICT);
    assert_eq!(first.load_post().await["yes_step"], "change");
    let given = first.send_link("given", None).await;
    assert_eq!(given.json["yes_step"], "given");
    let again = first.send_link("given", None).await;
    assert_eq!(again.status, StatusCode::OK);
    let own = first.send_link("wish", Some(NOTE)).await;
    assert_eq!(own.status, StatusCode::CONFLICT);
    let late = first.team.send_wish(&first.post, NOTE).await;
    assert_eq!(late.status, StatusCode::CONFLICT);
    let found = first.send_link("post", None).await.json;
    assert_eq!(
        (&found["person"], &found["is_own"]),
        (&json!(GUEST), &json!(true))
    );
}

#[tokio::test]
async fn hide_old_note() {
    let first = FirstWorld::build().await;
    first.team.send_wish(&first.post, NOTE).await;
    first.team.write_words(&first.post, "New beans.").await;
    let body = json!({ "code": first.code });
    let accounts = &first.team.world.accounts;
    let found = accounts.send((Method::POST, "/yes/open"), None, body).await;
    assert_eq!(found.json["posts"].as_array().unwrap().len(), 1);
    assert!(!found.json.to_string().contains(NOTE));
}

#[tokio::test]
async fn stop_answers_after_day() {
    let first = FirstWorld::build().await;
    first.end_day().await;
    for (end, text) in [("given", None), ("wish", Some(NOTE))] {
        let answer = first.send_link(end, text).await;
        assert_eq!(answer.status, StatusCode::CONFLICT, "{end}");
    }
    let found = first.send_link("post", None).await.json;
    assert_eq!(found["asked"]["post"]["is_missed"], true);
    let path = build_path(&first.post, "plan");
    first
        .team
        .send_editor((Method::DELETE, &path), Value::Null)
        .await;
    let gone = first.send_link("post", None).await;
    assert_eq!(gone.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn send_note_after_yes() {
    let first = FirstWorld::build().await;
    let early = first.send_link("note", Some(NOTE)).await;
    assert_eq!(early.status, StatusCode::CONFLICT);
    first.team.save_yes(&first.post).await;
    let sent = first.send_link("note", Some(NOTE)).await;
    assert_eq!(sent.status, StatusCode::NO_CONTENT);
    let mails = first.team.world.accounts.mailer.list_mails();
    let mail = mails.last().unwrap();
    assert_eq!(mail.to, EDITOR);
    assert!(mail
        .subject
        .ends_with("alex@example.com sent a note about your post"));
    assert!(mail.text.contains(NOTE) && mail.text.contains("does not stop it"));
    assert_eq!(first.load_post().await["yes_step"], "given");
    let empty = first.send_link("note", Some(" ")).await;
    assert_eq!(empty.status, StatusCode::BAD_REQUEST);
    for _ in 0..2 {
        first.send_link("note", Some(NOTE)).await;
    }
    let last = first.send_link("note", Some(NOTE)).await;
    assert_eq!(last.status, StatusCode::PAYMENT_REQUIRED);
}

#[tokio::test]
async fn send_first_email_once() {
    let first = FirstWorld::build().await;
    first.team.create_asked().await;
    let path = "/account/team/guests";
    let guest = json!({ "email": "kim@example.com" });
    first.team.world.send((Method::POST, path), guest).await;
    first.team.send_mails(15).await;
    first.team.send_mails(40).await;
    let mails = first.team.world.accounts.mailer.list_mails();
    let mails = mails.iter().filter(|mail| mail.to == "kim@example.com");
    let subjects: Vec<_> = mails.map(|mail| mail.subject.as_str()).collect();
    assert_eq!(subjects.len(), 2, "{subjects:?}");
    assert!(subjects
        .iter()
        .all(|text| text.contains("can this post go out")));
}

#[tokio::test]
async fn hide_ad_from_guest() {
    let first = FirstWorld::build().await;
    let mut post: Post = serde_json::from_value(first.post.clone()).unwrap();
    post.ad_id = Some(post.id);
    let posts = &first.team.world.posts;
    posts.save_post(&post).await.unwrap();
    assert_eq!(first.load_post().await["ad_id"], json!(post.id));
    let found = first.send_link("post", None).await.json;
    assert_eq!(found["asked"]["post"]["ad_id"], Value::Null);
}
