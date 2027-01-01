#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::account_world::Answer;
use common::email_world::EmailWorld;
use serde_json::{json, Value};

const PAGE: &str = "https://harbor.com/contact";

struct ListWorld {
    emails: EmailWorld,
}

fn build_site(host: &str) -> Value {
    json!({ "script": {
        "host": host, "name": "Harbor Roast", "texts": [],
        "addresses": [{ "address": format!("hello@{host}"), "page": "contact", "url": PAGE }],
    }})
}

fn build_company(title: &str, website: &str, email: &str) -> Value {
    json!({ "title": title, "website": website, "email": email })
}

impl ListWorld {
    async fn build() -> Self {
        Self {
            emails: EmailWorld::build().await,
        }
    }

    async fn send(&self, end: &str, body: Value) -> Answer {
        let id = self.emails.project["id"].as_str().unwrap();
        let path = format!("/projects/{id}/companies{end}");
        self.emails.posts.send((Method::POST, &path), body).await
    }

    async fn find(&self, website: &str) -> Answer {
        self.send("/look", json!({ "website": website })).await
    }

    async fn add(&self, companies: Vec<Value>) -> Answer {
        self.send("", json!({ "companies": companies })).await
    }
}

#[tokio::test]
async fn find_one_company() {
    let world = ListWorld::build().await;
    world.emails.set_site(Some(build_site("harbor.com")));
    let found = world.find("https://harbor.com/shop?x=1").await;
    assert_eq!(found.status, StatusCode::OK, "{}", found.json);
    assert_eq!(found.json["title"], "Harbor Roast");
    assert_eq!(found.json["website"], "harbor.com");
    assert_eq!(found.json["contact"]["address"], "hello@harbor.com");
    world.emails.set_site(Some(json!({})));
    let dark = world.find("oak-gym.com").await.json;
    assert_eq!(dark["title"], "Oak gym");
    assert_eq!(dark["contact"]["state"], "unread");
    let abroad = world.find("hof.de").await.json;
    assert_eq!(abroad["contact"]["state"], "abroad");
    for wrong in ["", "hello", "instagram.com/harbor"] {
        let answer = world.find(wrong).await;
        assert_eq!(answer.status, StatusCode::BAD_REQUEST, "{wrong}");
    }
}

#[tokio::test]
async fn show_known_company() {
    let world = ListWorld::build().await;
    let card = world
        .emails
        .add_company(("Mill Cafe", "hello@mill.com"))
        .await;
    let found = world.find("www.mill.com").await.json;
    assert_eq!(found["card_number"], card["number"]);
    assert_eq!(found["title"], "Mill Cafe");
    assert_eq!(found["contact"], Value::Null);
}

#[tokio::test]
async fn add_companies_once() {
    let world = ListWorld::build().await;
    let rows = vec![
        build_company("Harbor", "harbor.com", "hello@harbor.com"),
        build_company("Oak", "oak.com", ""),
        build_company("Harbor again", "www.harbor.com", ""),
    ];
    let added = world.add(rows.clone()).await;
    assert_eq!(added.status, StatusCode::CREATED, "{}", added.json);
    let titles: Vec<&Value> = added.json.as_array().unwrap().iter().collect();
    assert_eq!(titles.len(), 2);
    assert_eq!(titles[0]["title"], "Harbor");
    let first = &world.emails.project["statuses"][0]["id"];
    assert_eq!(&titles[1]["status_id"], first);
    assert_eq!(world.add(rows).await.json, json!([]));
}

#[tokio::test]
async fn reject_bad_list() {
    let world = ListWorld::build().await;
    let good = build_company("Harbor", "harbor.com", "");
    let bad = build_company("Oak", "oak.com", "hello");
    let answer = world.add(vec![good.clone(), bad]).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    assert!(answer.json["error"].as_str().unwrap().contains("Oak: "));
    let many = (0..21).map(|row| build_company("Shop", &format!("s{row}.com"), ""));
    let answer = world.add(many.collect()).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    assert_eq!(world.add(Vec::new()).await.status, StatusCode::BAD_REQUEST);
    assert_eq!(world.add(vec![good]).await.json[0]["number"], 1);
}
