use std::time::Duration;

use axum::http::{Method, StatusCode};
use serde_json::{json, Value};

use super::account_world::Answer;
use super::build_marketing_state;
use super::post_world::PostWorld;
use super::project_world::read_text;

pub const POSTAL: &str = "14 Harbor Street, Portland, OR 97201";

pub struct EmailWorld {
    pub posts: PostWorld,
    pub project: Value,
}

pub fn build_site(texts: &[&str]) -> Value {
    json!({ "script": {
        "name": "Fern Hotel", "language": "en", "texts": texts, "products": [], "pictures": [],
    }})
}

impl EmailWorld {
    pub async fn build() -> Self {
        let mut marketing = build_marketing_state();
        marketing.posts.monthly_posts = 100;
        marketing.posts.monthly_total = 1_000;
        let posts = PostWorld::build_from(marketing).await;
        let body = json!({ "name": "Sales", "short_name": "sal", "template": "sales" });
        let project = posts.send((Method::POST, "/projects"), body).await.json;
        Self { posts, project }
    }

    pub async fn build_ready(texts: &[&str]) -> Self {
        let world = Self::build().await;
        let body = json!({ "address": POSTAL });
        let saved = world
            .posts
            .send((Method::PUT, "/brand/postal-address"), body);
        assert_eq!(saved.await.status, StatusCode::NO_CONTENT);
        world.set_site(Some(build_site(texts)));
        world
    }

    pub fn set_site(&self, site: Option<Value>) {
        *self.posts.accounts.jobs.extracted.lock().unwrap() = site;
    }

    pub async fn add_company(&self, (title, email): (&str, &str)) -> Value {
        let status = &self.project["statuses"][0]["id"];
        let body = json!({ "title": title, "status_id": status, "email": email });
        let path = format!("/projects/{}/cards", read_text(&self.project["id"]));
        self.posts.send((Method::POST, &path), body).await.json
    }

    pub async fn run(&self, card: &Value, (method, end): (Method, &str), body: Value) -> Answer {
        let (project, id) = (read_text(&self.project["id"]), read_text(&card["id"]));
        let path = format!("/projects/{project}/cards/{id}{end}");
        self.posts.send((method, &path), body).await
    }

    pub async fn start(&self, card: &Value) -> Answer {
        self.run(card, (Method::POST, "/email"), json!({})).await
    }

    pub async fn wait(&self, card: &Value) -> Value {
        for _ in 0..200 {
            let desk = self.run(card, (Method::GET, "/email"), Value::Null).await;
            if desk.json["email"]["state"] != "writing" {
                return desk.json;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("The email is not ready.");
    }

    pub async fn write(&self, card: &Value) -> Value {
        let answer = self.start(card).await;
        assert_eq!(answer.status, StatusCode::ACCEPTED, "{}", answer.json);
        self.wait(card).await
    }
}
