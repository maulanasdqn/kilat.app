#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::account_world::{AccountWorld, Answer, PASSWORD};
use serde_json::{json, Value};

const OWNER: &str = "mara@example.com";
const ROBIN: &str = "robin@example.com";
const TEAM: &str = "/account/team";
const INVITES: &str = "/account/team/invites";
const JOIN: &str = "/account/invite/accepted";

struct TeamWorld {
    accounts: AccountWorld,
    owner: String,
}

impl TeamWorld {
    async fn build() -> Self {
        let accounts = AccountWorld::build().await;
        let owner = accounts.create_person_session(OWNER).await;
        Self { accounts, owner }
    }

    async fn send_invite(&self, email: &str) -> Answer {
        let call = (Method::POST, INVITES);
        let body = json!({ "email": email });
        self.accounts.send(call, Some(&self.owner), body).await
    }

    async fn load_team(&self, cookie: &str) -> Value {
        let call = (Method::GET, TEAM);
        let answer = self.accounts.send(call, Some(cookie), Value::Null).await;
        assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
        answer.json
    }

    async fn create_robin(&self) -> String {
        assert_eq!(self.send_invite(ROBIN).await.status, StatusCode::ACCEPTED);
        let body = json!({ "token": self.accounts.read_token(ROBIN), "password": PASSWORD });
        let call = (Method::POST, "/account/invite/account");
        let created = self.accounts.send(call, None, body).await;
        assert_eq!(created.status, StatusCode::CREATED, "{}", created.json);
        assert_eq!(created.json["email"], ROBIN);
        assert_eq!(created.json["is_confirmed"], true);
        assert_eq!(created.json["is_owner"], false);
        created.cookie.unwrap()
    }

    async fn remove(&self, cookie: &str, id: &str) -> StatusCode {
        let path = format!("/account/team/people/{id}");
        let call = (Method::DELETE, path.as_str());
        let answer = self.accounts.send(call, Some(cookie), Value::Null).await;
        answer.status
    }
}

#[tokio::test]
async fn join_with_new_account() {
    let world = TeamWorld::build().await;
    assert_eq!(world.send_invite(ROBIN).await.status, StatusCode::ACCEPTED);
    let token = world.accounts.read_token(ROBIN);
    let call = (Method::POST, "/account/invite");
    let read = world.accounts.send(call, None, json!({ "token": token }));
    let read = read.await.json;
    assert_eq!(read["sender_email"], OWNER);
    assert_eq!(read["has_account"], false);
    let robin = world.create_robin().await;
    let team = world.load_team(&world.owner).await;
    assert_eq!(team["people"][0]["email"], OWNER);
    assert_eq!(team["people"][0]["is_you"], true);
    assert_eq!(team["people"][1]["role"], "editor");
    assert_eq!(team["invites"], json!([]));
    assert_eq!(
        (&team["max"], &team["can_invite"]),
        (&json!(3), &json!(true))
    );
    let seen = world.load_team(&robin).await;
    assert_eq!(seen["can_invite"], false);
    let call = (Method::POST, INVITES);
    let body = json!({ "email": "kim@example.com" });
    let refused = world.accounts.send(call, Some(&robin), body).await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN);
    let owner_id = team["people"][0]["id"].as_str().unwrap();
    let status = world.remove(&robin, owner_id).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn join_with_old_account() {
    let world = TeamWorld::build().await;
    world.accounts.accept_email_link(OWNER, &world.owner).await;
    let robin = world.accounts.create_person_session(ROBIN).await;
    assert_eq!(world.send_invite(ROBIN).await.status, StatusCode::ACCEPTED);
    let body = json!({ "token": world.accounts.read_token(ROBIN) });
    let call = (Method::POST, JOIN);
    let visitor = world.accounts.send(call.clone(), None, body.clone()).await;
    assert_eq!(visitor.status, StatusCode::UNAUTHORIZED);
    let other = world
        .accounts
        .send(call.clone(), Some(&world.owner), body.clone());
    assert_eq!(other.await.status, StatusCode::BAD_REQUEST);
    let joined = world
        .accounts
        .send(call.clone(), Some(&robin), body.clone());
    let joined = joined.await;
    assert_eq!(joined.status, StatusCode::OK, "{}", joined.json);
    assert_eq!(joined.json["brand_count"], 2);
    assert_eq!(joined.json["is_owner"], false);
    let mails = world.accounts.mailer.list_mails();
    let news = mails.last().unwrap();
    assert_eq!(news.to, OWNER);
    assert_eq!(news.subject, "robin@example.com is in your team now");
    let again = world.accounts.send(call, Some(&robin), body).await;
    assert_eq!(again.status, StatusCode::OK);
    assert_eq!(world.accounts.mailer.list_mails().len(), mails.len());
}

#[tokio::test]
async fn reject_link_after_end() {
    let world = TeamWorld::build().await;
    let robin = world.create_robin().await;
    let body = json!({ "token": world.accounts.read_token(ROBIN) });
    let call = (Method::POST, JOIN);
    let opened = world
        .accounts
        .send(call.clone(), Some(&robin), body.clone());
    assert_eq!(opened.await.status, StatusCode::OK);
    let other = world
        .accounts
        .send(call.clone(), Some(&world.owner), body.clone());
    assert_eq!(other.await.status, StatusCode::BAD_REQUEST);
    let team = world.load_team(&world.owner).await;
    let id = team["people"][1]["id"].as_str().unwrap();
    world.remove(&world.owner, id).await;
    let closed = world.accounts.send(call, Some(&robin), body).await;
    assert_eq!(closed.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn stop_at_limit() {
    let world = TeamWorld::build().await;
    assert_eq!(
        world.send_invite("no email").await.status,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        world.send_invite(OWNER).await.status,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(world.send_invite(ROBIN).await.status, StatusCode::ACCEPTED);
    let kim = world.send_invite("kim@example.com").await;
    assert_eq!(kim.status, StatusCode::ACCEPTED);
    let full = world.send_invite("alex@example.com").await;
    assert_eq!(full.status, StatusCode::PAYMENT_REQUIRED);
    let team = world.load_team(&world.owner).await;
    let id = team["invites"][0]["id"].as_str().unwrap();
    let path = format!("{INVITES}/{id}");
    let call = (Method::DELETE, path.as_str());
    let stopped = world.accounts.send(call, Some(&world.owner), Value::Null);
    assert_eq!(stopped.await.status, StatusCode::NO_CONTENT);
    let alex = world.send_invite("alex@example.com").await;
    assert_eq!(alex.status, StatusCode::ACCEPTED);
}

#[tokio::test]
async fn remove_person_of_team() {
    let world = TeamWorld::build().await;
    let robin = world.create_robin().await;
    let team = world.load_team(&world.owner).await;
    let id = team["people"][1]["id"].as_str().unwrap();
    let owner_id = team["people"][0]["id"].as_str().unwrap();
    let status = world.remove(&world.owner, owner_id).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let status = world.remove(&world.owner, id).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let mails = world.accounts.mailer.list_mails();
    assert!(mails.last().unwrap().subject.contains("not in the team"));
    let alone = world.load_team(&robin).await;
    assert_eq!(alone["people"].as_array().unwrap().len(), 1);
    assert_eq!(alone["people"][0]["role"], "owner");
    let status = world.remove(&world.owner, id).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
