#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::account_world::Answer;
use common::email_world::EmailWorld;
use kilat_core::domain::shop::ShopDraft;
use serde_json::{json, Value};

const PAGE: &str = "https://harbor.com/pages/contact";

struct SalesWorld {
    emails: EmailWorld,
    shop: String,
}

fn build_contact(address: &str, texts: &[&str]) -> Value {
    json!({ "script": {
        "host": "harbor.com", "texts": texts,
        "addresses": [{ "address": address, "page": "contact", "url": PAGE }],
    }})
}

impl SalesWorld {
    async fn build(domain: &str) -> Self {
        let emails = EmailWorld::build().await;
        let accounts = &emails.posts.accounts;
        let row = json!({
            "source": "shopify", "domain": domain, "name": "Harbor Roast",
            "currency": "USD", "product_count": 120,
        });
        let draft: ShopDraft = serde_json::from_value(row).unwrap();
        let saved = accounts.shops.save_shop(accounts.catalog_id, &draft);
        let shop = saved.await.unwrap();
        Self {
            emails,
            shop: shop.id.to_string(),
        }
    }

    async fn send(&self, (method, end): (Method, &str), body: Value) -> Answer {
        let path = format!("/shops/{}/sales{end}", self.shop);
        self.emails.posts.send((method, &path), body).await
    }

    async fn add(&self, project: &Value, email: &str) -> Answer {
        let body = json!({
            "project_id": project["id"], "title": "Harbor Roast",
            "website": "harbor.com", "email": email,
        });
        self.send((Method::POST, ""), body).await
    }

    async fn find_contact(&self, site: Option<Value>) -> Value {
        self.emails.set_site(site);
        let answer = self.send((Method::POST, "/contact"), json!({})).await;
        assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
        answer.json
    }
}

#[tokio::test]
async fn add_shop_to_sales() {
    let world = SalesWorld::build("harbor.com").await;
    let desk = world.send((Method::GET, ""), Value::Null).await.json;
    assert_eq!(desk["website"], "harbor.com");
    assert_eq!(desk["projects"][0]["name"], "Sales");
    assert_eq!(desk["projects"][0]["status"], "Candidate");
    assert_eq!(desk["projects"][0]["card_number"], Value::Null);
    let project = &world.emails.project;
    let added = world.add(project, "hello@harbor.com").await;
    assert_eq!(added.status, StatusCode::CREATED, "{}", added.json);
    assert_eq!(added.json["title"], "Harbor Roast");
    assert_eq!(added.json["website"], "harbor.com");
    assert_eq!(added.json["status_id"], project["statuses"][0]["id"]);
    let again = world.add(project, "other@harbor.com").await;
    assert_eq!(again.status, StatusCode::OK);
    assert_eq!(again.json["id"], added.json["id"]);
    let desk = world.send((Method::GET, ""), Value::Null).await.json;
    assert_eq!(desk["projects"][0]["card_number"], added.json["number"]);
}

#[tokio::test]
async fn write_facts_as_note() {
    let world = SalesWorld::build("harbor.com").await;
    let facts = world.send((Method::GET, "/facts"), Value::Null).await.json;
    let card = world.add(&world.emails.project, "").await.json;
    let call = (Method::GET, "/events");
    let events = world.emails.run(&card, call, Value::Null).await.json;
    let notes: Vec<&Value> = events
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["kind"] == "note")
        .collect();
    assert_eq!(facts["lines"], json!(["They sell 120 products"]));
    assert_eq!(notes.len(), 1, "{events}");
    let text = "What kilat knows: They sell 120 products";
    assert_eq!(notes[0]["text"], text);
}

#[tokio::test]
async fn find_contact_on_site() {
    let world = SalesWorld::build("harbor.com").await;
    let found = world.find_contact(Some(build_contact("hello@harbor.com", &[])));
    let wanted = json!({
        "state": "found", "address": "hello@harbor.com", "page": "contact",
        "page_url": PAGE, "has_refusal": false,
    });
    assert_eq!(found.await, wanted);
    let none = world.find_contact(Some(build_contact("jobs@harbor.com", &[])));
    assert_eq!(none.await["state"], "missing");
    let closed = ["Do not use this email address for advertising."];
    let site = build_contact("hello@harbor.com", &closed);
    let closed = world.find_contact(Some(site)).await;
    assert_eq!(closed["state"], "closed");
    assert_eq!(closed["address"], Value::Null);
}

#[tokio::test]
async fn show_company_with_no() {
    let world = SalesWorld::build("harbor.com").await;
    let card = world
        .emails
        .add_company(("Harbor", "hello@harbor.com"))
        .await;
    let call = (Method::POST, "/email/no");
    let saved = world.emails.run(&card, call, json!({})).await;
    assert!(saved.status.is_success(), "{}", saved.json);
    let site = build_contact("hello@harbor.com", &[]);
    assert_eq!(world.find_contact(Some(site)).await["has_refusal"], true);
    let desk = world.send((Method::GET, ""), Value::Null).await.json;
    assert_eq!(desk["projects"][0]["card_number"], card["number"]);
}

#[tokio::test]
async fn read_no_site_abroad() {
    let world = SalesWorld::build("harbor.de").await;
    let found = world.find_contact(None).await;
    assert_eq!(found["state"], "abroad");
}

#[tokio::test]
async fn reject_wrong_company() {
    let world = SalesWorld::build("harbor.com").await;
    let body = json!({ "name": "Work", "short_name": "DEV", "template": "development" });
    let call = (Method::POST, "/projects");
    let work = world.emails.posts.send(call, body).await.json;
    let wrong = world.add(&work, "").await;
    assert_eq!(wrong.status, StatusCode::BAD_REQUEST);
    let wrong = world.add(&world.emails.project, "hello").await;
    assert_eq!(wrong.status, StatusCode::BAD_REQUEST);
}
