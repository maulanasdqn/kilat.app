#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::account_world::{AccountWorld, Answer, TEAM_EMAIL};
use serde_json::{json, Value};

const OWNER: &str = "mara@example.com";
const OTHER: &str = "robin@example.com";
const UNKNOWN: &str = "7b0f9a3e-52a1-4b8e-9a43-0f2f6f7f1c11";

struct ProjectWorld {
    accounts: AccountWorld,
    owner: String,
    project: Value,
}

impl ProjectWorld {
    async fn build() -> Self {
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

    async fn send(&self, (method, path): (Method, &str), body: Value) -> Answer {
        self.accounts
            .send((method, path), Some(&self.owner), body)
            .await
    }

    async fn try_run(&self, method: Method, (end, body): (&str, Value)) -> Answer {
        let path = format!("/projects/{}{end}", read_text(&self.project["id"]));
        self.send((method, &path), body).await
    }

    async fn run(&self, method: Method, (end, body): (&str, Value)) -> Value {
        let answer = self.try_run(method, (end, body)).await;
        assert!(answer.status.is_success(), "{end} {}", answer.json);
        answer.json
    }

    fn get_status(&self, place: usize) -> Value {
        self.project["statuses"][place]["id"].clone()
    }

    async fn add_card(&self, title: &str, place: usize) -> Value {
        let body = json!({ "title": title, "status_id": self.get_status(place), "value": 360_000 });
        self.run(Method::POST, ("/cards", body)).await
    }
}

fn read_text(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}

fn build_part(name: &str) -> Value {
    json!({ "name": name, "color": "purple" })
}

#[tokio::test]
async fn count_open_cards_only() {
    let world = ProjectWorld::build().await;
    let first = world.add_card("Harbor Roast", 1).await;
    let second = world.add_card("Northbeam", 0).await;
    assert_eq!(
        (&first["number"], &second["number"]),
        (&json!(1), &json!(2))
    );
    let end = format!("/cards/{}/place", read_text(&second["id"]));
    let body = json!({ "status_id": world.get_status(4), "place": 0 });
    let moved = world.run(Method::PUT, (&end, body)).await;
    assert_eq!(moved["status_id"], world.get_status(4));
    let list = world.send((Method::GET, "/projects"), Value::Null).await;
    assert_eq!(list.json[0]["open_count"], 1);
    assert_eq!(list.json[0]["open_value"], 360_000);
    assert_eq!(list.json[0]["short_name"], "SAL");
}

#[tokio::test]
async fn update_only_sent_fields() {
    let world = ProjectWorld::build().await;
    let card = world.add_card("Harbor Roast", 0).await;
    let board = world.run(Method::GET, ("", Value::Null)).await;
    let person = &board["people"][0];
    assert_eq!(person["email"], OWNER);
    let end = format!("/cards/{}", read_text(&card["id"]));
    let body =
        json!({ "text": "Asked for a sample", "person_id": person["id"], "priority": "high" });
    world.run(Method::PUT, (&end, body)).await;
    let cleared = json!({ "person_id": null, "value": null });
    world.run(Method::PUT, (&end, cleared)).await;
    let saved = world.run(Method::GET, (&end, Value::Null)).await;
    assert_eq!(saved["text"], "Asked for a sample");
    assert_eq!(saved["priority"], "high");
    assert_eq!(saved["title"], "Harbor Roast");
    assert_eq!(
        (&saved["person_id"], &saved["value"]),
        (&Value::Null, &Value::Null)
    );
    for wrong in [
        json!({ "title": " " }),
        json!({ "email": "kitchen" }),
        json!({ "priority": "x" }),
    ] {
        let answer = world.try_run(Method::PUT, (&end, wrong)).await;
        assert_eq!(answer.status, StatusCode::BAD_REQUEST, "{}", answer.json);
    }
    world.try_run(Method::DELETE, (&end, Value::Null)).await;
    let gone = world.try_run(Method::GET, (&end, Value::Null)).await;
    assert_eq!(gone.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn delete_status_after_move() {
    let world = ProjectWorld::build().await;
    let changed = world
        .run(Method::POST, ("/statuses", build_part("Sample sent")))
        .await;
    let own = changed["statuses"][4]["id"].clone();
    let card = json!({ "title": "Harbor Roast", "status_id": own });
    world.run(Method::POST, ("/cards", card)).await;
    let end = format!("/statuses/{}", read_text(&own));
    let answer = world.try_run(Method::DELETE, (&end, Value::Null)).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    let to = format!("{end}?to={}", read_text(&world.get_status(1)));
    let changed = world.run(Method::DELETE, (&to, Value::Null)).await;
    assert_eq!(changed["statuses"].as_array().unwrap().len(), 6);
    let board = world.run(Method::GET, ("", Value::Null)).await;
    assert_eq!(board["cards"][0]["status_id"], world.get_status(1));
    let fixed = format!("/statuses/{}", read_text(&world.get_status(0)));
    let answer = world.try_run(Method::DELETE, (&fixed, Value::Null)).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    let place = format!("{fixed}/place");
    let changed = world
        .run(Method::PUT, (&place, json!({ "place": 5 })))
        .await;
    assert_eq!(changed["statuses"][5]["name"], "Candidate");
}

#[tokio::test]
async fn hide_projects_of_others() {
    let world = ProjectWorld::build().await;
    let card = world.add_card("Harbor Roast", 0).await;
    let other = world.accounts.create_person_session(OTHER).await;
    let path = format!("/projects/{}", read_text(&world.project["id"]));
    let card_path = format!("{path}/cards/{}", read_text(&card["id"]));
    for (method, path) in [
        (Method::GET, &path),
        (Method::GET, &card_path),
        (Method::DELETE, &card_path),
    ] {
        let answer = world
            .accounts
            .send((method, path), Some(&other), Value::Null)
            .await;
        assert_eq!(answer.status, StatusCode::NOT_FOUND, "{path}");
    }
    let list = (Method::GET, "/projects");
    let list = world.accounts.send(list, Some(&other), Value::Null).await;
    assert_eq!(list.json, json!([]));
    let end = format!("/projects/{UNKNOWN}");
    let answer = world.send((Method::GET, &end), Value::Null).await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn update_name_and_labels() {
    let world = ProjectWorld::build().await;
    let same = json!({ "name": "Other", "short_name": "SAL", "template": "development" });
    let answer = world.send((Method::POST, "/projects"), same).await;
    assert_eq!(answer.status, StatusCode::CONFLICT);
    let changed = world
        .run(Method::PUT, ("", json!({ "name": "Shops" })))
        .await;
    assert_eq!(changed["name"], "Shops");
    let changed = world
        .run(Method::POST, ("/labels", build_part("Coffee")))
        .await;
    let label = changed["labels"][0]["id"].clone();
    let card = json!({
        "title": "Harbor Roast", "status_id": world.get_status(0), "label_ids": [label, UNKNOWN]
    });
    let card = world.run(Method::POST, ("/cards", card)).await;
    assert_eq!(card["label_ids"], json!([label]));
    let end = format!("/labels/{}", read_text(&label));
    world.run(Method::PUT, (&end, build_part("Tea"))).await;
    world.run(Method::DELETE, (&end, Value::Null)).await;
    let board = world.run(Method::GET, ("", Value::Null)).await;
    assert_eq!(board["cards"][0]["label_ids"], json!([]));
    let body = json!({ "is_archived": true });
    let changed = world.run(Method::PUT, ("/archive", body)).await;
    assert!(changed["archived_at"].is_string());
}

#[tokio::test]
async fn list_staff_for_team() {
    let accounts = AccountWorld::build().await;
    let team = accounts.create_person_session(TEAM_EMAIL).await;
    let body = json!({ "name": "Sales", "short_name": "SAL", "template": "sales" });
    let start = (Method::POST, "/projects");
    let created = accounts.send(start, Some(&team), body).await;
    let path = format!("/projects/{}", read_text(&created.json["id"]));
    let board = accounts
        .send((Method::GET, &path), Some(&team), Value::Null)
        .await;
    assert_eq!(board.json["people"][0]["email"], TEAM_EMAIL);
}
