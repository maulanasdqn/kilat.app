#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use chrono::{Duration, Utc};
use common::email_world::EmailWorld;
use common::project_world::read_text;
use serde_json::{json, Value};

const SITE: [&str; 2] = [
    "Breakfast from farms near us",
    "Fern Hotel, 2 Pine Road, Salem, OR 97301",
];
const HOTEL: (&str, &str) = ("Fern Hotel", "hello@fernhotel.com");

fn build_day(days: i64) -> String {
    (Utc::now().date_naive() + Duration::days(days)).to_string()
}

async fn send(world: &EmailWorld, card: &Value, days: i64) {
    let body = json!({ "day": build_day(days) });
    let saved = world.run(card, (Method::POST, "/email/sent"), body).await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.json);
}

async fn load_list(world: &EmailWorld) -> Value {
    let path = format!("/projects/{}/emails", read_text(&world.project["id"]));
    let list = world.posts.send((Method::GET, &path), Value::Null).await;
    assert_eq!(list.status, StatusCode::OK, "{}", list.json);
    list.json
}

async fn load_count(world: &EmailWorld) -> Value {
    let call = (Method::GET, "/projects/work");
    let work = world.posts.send(call, Value::Null).await;
    work.json["emails"][0]["count"].clone()
}

#[tokio::test]
async fn write_two_more() {
    let world = EmailWorld::build_ready(&SITE).await;
    let card = world.add_company(HOTEL).await;
    let first = world.write(&card).await;
    send(&world, &card, 3).await;
    let early = world.start(&card).await;
    assert_eq!(early.status, StatusCode::BAD_REQUEST, "{}", early.json);
    let body = json!({ "day": build_day(-1) });
    world.run(&card, (Method::PUT, ""), body).await;
    assert_eq!(world.wait(&card).await["next_turn"], 2);
    let second = world.write(&card).await;
    assert_eq!(
        (&second["email"]["turn"], &second["next_turn"]),
        (&json!(2), &json!(2))
    );
    let count = |desk: &Value| read_text(&desk["email"]["text"]).len();
    assert!(count(&second) < count(&first), "{second}");
    send(&world, &card, -1).await;
    assert_eq!(world.write(&card).await["email"]["turn"], 3);
    send(&world, &card, -1).await;
    let desk = world.wait(&card).await;
    assert_eq!(
        (&desk["next_turn"], &desk["sent_count"]),
        (&Value::Null, &json!(3))
    );
    assert_eq!(world.start(&card).await.status, StatusCode::BAD_REQUEST);
    assert_eq!(load_count(&world).await, Value::Null);
}

#[tokio::test]
async fn list_waiting_emails() {
    let world = EmailWorld::build_ready(&SITE).await;
    let card = world.add_company(HOTEL).await;
    let new = world.add_company(("Oak Gym", "hi@oakgym.com")).await;
    world.add_company(("Elm House", "")).await;
    world.write(&card).await;
    send(&world, &card, 0).await;
    world.write(&new).await;
    let list = load_list(&world).await;
    let rows = list["emails"].as_array().unwrap();
    assert_eq!(rows.len(), 2, "{list}");
    assert_eq!(
        (&rows[0]["title"], &rows[0]["turn"]),
        (&json!("Oak Gym"), &json!(1))
    );
    assert!(rows[0]["subject"].is_string());
    let second = (
        &rows[1]["turn"],
        &rows[1]["subject"],
        &rows[1]["quiet_days"],
    );
    assert_eq!(second, (&json!(2), &Value::Null, &json!(0)));
    assert_eq!(list["missing"][0]["title"], "Elm House");
    assert_eq!(load_count(&world).await, 2);
    for card in [&card, &new] {
        let no = world.run(card, (Method::POST, "/email/no"), Value::Null);
        assert_eq!(no.await.status, StatusCode::OK);
    }
    let list = load_list(&world).await;
    assert_eq!(list["emails"], json!([]));
    assert_eq!(list["closed"], json!(["Oak Gym", "Fern Hotel"]));
    assert_eq!(load_count(&world).await, Value::Null);
}

#[tokio::test]
async fn write_new_address() {
    let world = EmailWorld::build_ready(&SITE).await;
    let card = world.add_company(HOTEL).await;
    world.write(&card).await;
    send(&world, &card, 3).await;
    let body = json!({ "email": "robin@fernhotel.com" });
    world.run(&card, (Method::PUT, ""), body).await;
    let desk = world.wait(&card).await;
    assert_eq!(
        (&desk["email"], &desk["sent_count"]),
        (&Value::Null, &json!(0))
    );
    let desk = world.write(&card).await;
    assert_eq!(desk["email"]["address"], "robin@fernhotel.com");
}
