use axum::http::{Method, StatusCode};
use chrono::{Duration, Utc};
use kilat_api::http::marketing::post_letters::send_daily_mails;
use kilat_api::http::marketing::post_review::yes_mails::send_yes_mails;
use kilat_core::domain::mail_port::Mail;
use serde_json::{json, Value};

use super::account_world::Answer;
use super::post_world::PostWorld;

pub const OWNER: &str = "first@example.com";
pub const EDITOR: &str = "tess@example.com";
pub const RULE: &str = "/posts/yes";

pub struct YesWorld {
    pub world: PostWorld,
    pub editor: String,
}

impl YesWorld {
    pub async fn build() -> Self {
        let world = PostWorld::build().await;
        let accounts = &world.accounts;
        accounts.accept_email_link(OWNER, &world.cookie).await;
        let editor = accounts.create_person_session(EDITOR).await;
        accounts.accept_email_link(EDITOR, &editor).await;
        accounts.people.join_workspace((EDITOR, OWNER));
        let world = Self { world, editor };
        let rule = world.save_rule(true).await;
        assert_eq!(rule.status, StatusCode::NO_CONTENT);
        world
    }

    pub async fn save_rule(&self, has_owner_yes: bool) -> Answer {
        let body = json!({ "has_owner_yes": has_owner_yes });
        self.world.send((Method::PUT, RULE), body).await
    }

    pub async fn send_editor(&self, call: (Method, &str), body: Value) -> Answer {
        let accounts = &self.world.accounts;
        accounts.send(call, Some(&self.editor), body).await
    }

    pub async fn create_asked(&self) -> Value {
        let post = self
            .world
            .create_post(json!({ "idea": "Fresh beans" }))
            .await;
        self.write_words(&post, "Fresh beans.").await;
        let path = build_path(&post, "plan");
        let plan =
            json!({ "places": ["instagram"], "time_zone": "UTC", "time": { "kind": "tomorrow" } });
        let answer = self.send_editor((Method::POST, path.as_str()), plan).await;
        assert_eq!(answer.status, StatusCode::OK);
        answer.json
    }

    pub async fn write_words(&self, post: &Value, first_line: &str) -> Value {
        let path = build_path(post, "words");
        let words = json!({ "first_line": first_line, "text": "Ours do.", "last_line": "" });
        self.send_editor((Method::PUT, path.as_str()), words)
            .await
            .json
    }

    pub async fn save_yes(&self, post: &Value) -> Answer {
        let path = build_path(post, "yes");
        let body = json!({ "key": post["yes_key"] });
        self.world.send((Method::PUT, path.as_str()), body).await
    }

    pub async fn send_wish(&self, post: &Value, text: &str) -> Answer {
        let body = json!({ "key": post["yes_key"], "text": text });
        self.world.update_post(post, ("wish", body)).await
    }

    pub async fn list_asked(&self) -> Value {
        self.world.send((Method::GET, RULE), Value::Null).await.json
    }

    pub async fn send_mails(&self, minutes: i64) -> Vec<Mail> {
        let accounts = &self.world.accounts;
        let count = accounts.mailer.list_mails().len();
        let now = Utc::now() + Duration::minutes(minutes);
        send_yes_mails(&accounts.state, now).await.unwrap();
        accounts.mailer.list_mails().split_off(count)
    }

    pub async fn send_daily(&self) -> Vec<Mail> {
        let accounts = &self.world.accounts;
        let count = accounts.mailer.list_mails().len();
        let morning = Utc::now().date_naive() + Duration::days(1);
        let morning = morning.and_hms_opt(9, 0, 0).unwrap().and_utc();
        send_daily_mails(&accounts.state, morning).await.unwrap();
        accounts.mailer.list_mails().split_off(count)
    }

    pub async fn list_tasks(&self, cookie: &str) -> Value {
        let call = (Method::GET, "/posts/waiting");
        let accounts = &self.world.accounts;
        let answer = accounts.send(call, Some(cookie), Value::Null).await;
        let rows = answer.json.as_array().unwrap().iter();
        rows.map(|row| row["task"].clone()).collect()
    }
}

pub fn build_path(post: &Value, end: &str) -> String {
    format!("/posts/{}/{end}", post["id"].as_str().unwrap())
}
