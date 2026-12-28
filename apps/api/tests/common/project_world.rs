use axum::http::{Method, StatusCode};
use serde_json::{json, Value};

use super::account_world::{AccountWorld, Answer};

pub const OWNER: &str = "mara@example.com";

pub struct ProjectWorld {
    pub accounts: AccountWorld,
    owner: String,
    pub project: Value,
}

impl ProjectWorld {
    pub async fn build() -> Self {
        let accounts = AccountWorld::build().await;
        let owner = accounts.create_person_session(OWNER).await;
        let mut world = Self {
            accounts,
            owner,
            project: Value::Null,
        };
        let body = json!({ "name": "Sales", "short_name": "sal", "template": "sales" });
        let created = world.send((Method::POST, "/projects"), body).await;
        assert_eq!(created.status, StatusCode::CREATED, "{}", created.json);
        world.project = created.json;
        world
    }

    pub async fn send(&self, (method, path): (Method, &str), body: Value) -> Answer {
        self.accounts
            .send((method, path), Some(&self.owner), body)
            .await
    }

    pub async fn try_run(&self, method: Method, (end, body): (&str, Value)) -> Answer {
        let path = format!("/projects/{}{end}", read_text(&self.project["id"]));
        self.send((method, &path), body).await
    }

    pub async fn run(&self, method: Method, (end, body): (&str, Value)) -> Value {
        let answer = self.try_run(method, (end, body)).await;
        assert!(answer.status.is_success(), "{end} {}", answer.json);
        answer.json
    }

    pub fn get_owner(&self) -> &str {
        &self.owner
    }

    pub fn get_status(&self, place: usize) -> Value {
        self.project["statuses"][place]["id"].clone()
    }

    pub async fn add_card(&self, title: &str, place: usize) -> Value {
        let body = json!({ "title": title, "status_id": self.get_status(place), "value": 360_000 });
        self.run(Method::POST, ("/cards", body)).await
    }
}

pub fn read_text(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}
