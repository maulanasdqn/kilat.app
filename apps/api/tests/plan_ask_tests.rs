#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use chrono::Utc;
use common::account_world::Answer;
use common::credit_world::CreditWorld;
use futures_util::future::join_all;
use kilat_api::http::marketing::ask_letters::send_open_mails;
use kilat_core::domain::mail_port::Mail;
use serde_json::{json, Value};

const OWNER: &str = "first@example.com";
const EDITOR: &str = "tess@example.com";
const ASK: &str = "/credits/ask";

struct TeamWorld {
    world: CreditWorld,
    editor: String,
}

impl TeamWorld {
    async fn build(trial_credits: i64) -> Self {
        let world = CreditWorld::build(trial_credits).await;
        world.accept_email().await;
        let team = Self {
            editor: String::new(),
            world,
        };
        let editor = team.add_editor(EDITOR).await;
        Self { editor, ..team }
    }

    async fn add_editor(&self, email: &str) -> String {
        let accounts = &self.world.posts.accounts;
        let cookie = accounts.create_person_session(email).await;
        accounts.accept_email_link(email, &cookie).await;
        accounts.people.join_workspace((email, OWNER));
        cookie
    }

    async fn send(&self, cookie: &str, call: (Method, &str), body: Value) -> Answer {
        let accounts = &self.world.posts.accounts;
        accounts.send(call, Some(cookie), body).await
    }

    async fn send_ask(&self, cookie: &str, way: &str) -> Answer {
        let body = json!({ "way": way, "idea": "Fresh\nbeans on Friday", "product_text": "Decaf" });
        self.send(cookie, (Method::POST, ASK), body).await
    }

    async fn load_idea(&self) -> Answer {
        let path = (Method::GET, "/credits/ask/idea");
        self.send(&self.editor, path, Value::Null).await
    }

    fn list_mails(&self, subject: &str) -> Vec<Mail> {
        let mails = self.world.posts.accounts.mailer.list_mails();
        let found = mails.into_iter();
        found
            .filter(|mail| mail.subject.contains(subject))
            .collect()
    }

    async fn send_open(&self) -> Vec<Mail> {
        let state = &self.world.posts.accounts.state;
        send_open_mails(state, Utc::now()).await.unwrap();
        self.list_mails("you can write your post now")
    }
}

#[tokio::test]
async fn send_idea_to_owner() {
    let team = TeamWorld::build(40).await;
    let answer = team.send(&team.editor, (Method::GET, ASK), Value::Null);
    let view = answer.await.json;
    assert_eq!(view["owner_email"], OWNER);
    assert_eq!(view["can_email"], true);
    assert_eq!(view["asked_by"], Value::Null);
    let answer = team.send_ask(&team.editor, "email").await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
    assert_eq!(answer.json["asked_by"], "you");
    let mails = team.list_mails("Your team wants");
    assert_eq!(mails.len(), 1);
    assert_eq!(mails[0].to, OWNER);
    let text = &mails[0].text;
    assert!(
        text.contains("tess@example.com works on this idea"),
        "{text}"
    );
    assert!(text.contains("“Fresh beans on Friday”"), "{text}");
    assert!(text.contains("Starter costs $49 a month"), "{text}");
    let idea = team.load_idea().await;
    assert_eq!(idea.json["product_text"], "Decaf");
    let body = json!({ "way": "link", "idea": "", "ad_id": uuid::Uuid::new_v4() });
    let answer = team.send(&team.editor, (Method::POST, ASK), body).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
    let idea = team.load_idea().await;
    assert_eq!(idea.json["product_text"], "Decaf");
}

#[tokio::test]
async fn send_daily_email() {
    let team = TeamWorld::build(40).await;
    let second = team.add_editor("ravi@example.com").await;
    let asks = [&team.editor, &second, &team.editor, &second];
    let answers = join_all(asks.map(|cookie| team.send_ask(cookie, "email"))).await;
    assert!(answers.iter().all(|answer| answer.status == StatusCode::OK));
    assert_eq!(team.list_mails("Your team wants").len(), 1);
    let answer = team.send_ask(&second, "email").await.json;
    assert!(answer["asked_by"].is_string());
}

#[tokio::test]
async fn send_open_mail_once() {
    let team = TeamWorld::build(40).await;
    team.send_ask(&team.editor, "link").await;
    assert_eq!(team.list_mails("Your team wants").len(), 0);
    assert_eq!(team.send_open().await.len(), 0);
    let body = json!({ "plan": "starter", "is_today": true });
    let call = (Method::POST, "/credits/checkout");
    let paid = team.world.posts.send(call, body).await;
    assert!(paid.status.is_success());
    let call = (Method::POST, "/credits/new-plan");
    team.world.posts.send(call, Value::Null).await;
    let mails = team.send_open().await;
    assert_eq!(mails.len(), 1);
    assert_eq!(mails[0].to, EDITOR);
    assert_eq!(team.send_open().await.len(), 1);
}

#[tokio::test]
async fn reject_ask_with_credits() {
    let team = TeamWorld::build(500).await;
    let answer = team.send_ask(&team.editor, "email").await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    let owner = team.world.posts.cookie.clone();
    let answer = team.send_ask(&owner, "email").await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn show_idea_to_owner() {
    let team = TeamWorld::build(40).await;
    let offers = team.world.load("/credits/offers").await;
    assert_eq!(offers["asked"], Value::Null);
    team.send_ask(&team.editor, "link").await;
    let offers = team.world.load("/credits/offers").await;
    let wanted = json!({ "email": EDITOR, "idea": "Fresh beans on Friday" });
    assert_eq!(offers["asked"], wanted);
}

#[tokio::test]
async fn show_owner_before_login() {
    let team = TeamWorld::build(40).await;
    team.world.posts.accounts.people.hide_person(OWNER);
    let answer = team.send(&team.editor, (Method::GET, ASK), Value::Null);
    let view = answer.await.json;
    assert_eq!(view["owner_email"], OWNER);
    assert_eq!(view["can_email"], false);
    let answer = team.send_ask(&team.editor, "email").await;
    assert_eq!(answer.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(team.list_mails("Your team wants").len(), 0);
}

#[tokio::test]
async fn send_ask_with_credits() {
    let team = TeamWorld::build(150).await;
    let send_ask = |posts: i64| {
        let body = json!({ "way": "email", "posts": posts });
        team.send(&team.editor, (Method::POST, ASK), body)
    };
    assert_eq!(send_ask(2).await.status, StatusCode::BAD_REQUEST);
    let answer = send_ask(4).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
    assert_eq!(team.list_mails("Your team wants").len(), 1);
    assert_eq!(team.send_open().await.len(), 0);
}
