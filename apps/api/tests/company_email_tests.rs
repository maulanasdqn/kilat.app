#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use std::sync::atomic::Ordering;

use axum::http::{Method, StatusCode};
use common::email_world::{build_site, EmailWorld, POSTAL};
use common::fake_email::QUOTE;
use serde_json::{json, Value};

const SITE: [&str; 2] = [QUOTE, "Fern Hotel, 2 Pine Road, Salem, OR 97301"];
const HOTEL: (&str, &str) = ("Fern Hotel", "hello@fernhotel.com");

#[tokio::test]
async fn write_email_from_site() {
    let world = EmailWorld::build_ready(&SITE).await;
    let card = world.add_company(HOTEL).await;
    let desk = world.write(&card).await;
    let email = &desk["email"];
    assert_eq!(email["state"], "ready", "{desk}");
    assert_eq!(email["subject"], "Coffee for your breakfast room");
    assert!(email["text"].as_str().unwrap().starts_with("Hello,\n\n"));
    let reason = json!({ "text": QUOTE, "link": "https://fernhotel.com" });
    assert_eq!(email["reasons"], json!([reason]));
    let end =
        format!("This is an offer from Glow, {POSTAL}. Reply \"no\" and we do not write again");
    assert_eq!(desk["end"], end.as_str());
    assert_eq!(email["writer"], "first@example.com");
}

#[tokio::test]
async fn write_plain_email() {
    let world = EmailWorld::build_ready(&SITE[1..]).await;
    let card = world.add_company(HOTEL).await;
    let desk = world.write(&card).await;
    assert_eq!(desk["email"]["state"], "ready", "{desk}");
    assert_eq!(desk["email"]["reasons"], json!([]));
}

#[tokio::test]
async fn wait_for_country() {
    let world = EmailWorld::build_ready(&SITE[..1]).await;
    let card = world.add_company(HOTEL).await;
    assert_eq!(world.write(&card).await["email"]["state"], "asking");
    let wish = json!({ "is_in_us": true });
    let answer = world.run(&card, (Method::POST, "/email"), wish).await;
    assert_eq!(answer.status, StatusCode::ACCEPTED, "{}", answer.json);
    assert_eq!(world.wait(&card).await["email"]["state"], "ready");
    let other = world.add_company(("Hof", "hallo@hof.de")).await;
    let answer = world.start(&other).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn validate_two_addresses() {
    let world = EmailWorld::build().await;
    world.set_site(Some(build_site(&SITE)));
    let card = world.add_company(HOTEL).await;
    let empty = world.add_company(("Oak Gym", "")).await;
    for card in [&card, &empty] {
        let answer = world.start(card).await;
        assert_eq!(answer.status, StatusCode::BAD_REQUEST, "{}", answer.json);
    }
    let body = json!({ "address": "Portland" });
    let call = (Method::PUT, "/brand/postal-address");
    let answer = world.posts.send(call, body).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn save_sent_email() {
    let world = EmailWorld::build_ready(&SITE).await;
    let card = world.add_company(HOTEL).await;
    world.write(&card).await;
    let words = json!({ "subject": "Two bags", "text": "Hello, can I come by?" });
    let answer = world.run(&card, (Method::PUT, "/email"), words).await;
    assert_eq!(
        answer.json["email"]["subject"], "Two bags",
        "{}",
        answer.json
    );
    for _ in 0..2 {
        let body = json!({ "day": "2027-01-04" });
        let saved = world.run(&card, (Method::POST, "/email/sent"), body).await;
        assert_eq!(saved.status, StatusCode::OK, "{}", saved.json);
        assert_eq!(saved.json["status_id"], world.project["statuses"][1]["id"]);
        assert_eq!(saved.json["day"], "2027-01-04");
    }
    let events = world
        .run(&card, (Method::GET, "/events"), Value::Null)
        .await;
    let events = events.json.as_array().unwrap().clone();
    let kinds: Vec<&str> = events
        .iter()
        .filter_map(|row| row["kind"].as_str())
        .collect();
    assert_eq!(kinds, ["added", "emailed", "moved"]);
    assert_eq!(events[1]["text"], "Hello, can I come by?");
    let again = world.start(&card).await;
    assert_eq!(again.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn hold_closed_address() {
    let world = EmailWorld::build_ready(&SITE).await;
    let card = world.add_company(HOTEL).await;
    world.write(&card).await;
    let saved = world
        .run(&card, (Method::POST, "/email/no"), Value::Null)
        .await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.json);
    let desk = world.wait(&card).await;
    assert_eq!(
        (&desk["email"], &desk["has_no"]),
        (&Value::Null, &json!(true))
    );
    let same = world.add_company(("Fern", "HELLO@fernhotel.com")).await;
    for card in [&card, &same] {
        assert_eq!(world.start(card).await.status, StatusCode::BAD_REQUEST);
    }
    let body = json!({ "day": "2027-01-04" });
    let sent = world.run(&card, (Method::POST, "/email/sent"), body).await;
    assert_eq!(sent.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn hold_old_words() {
    let world = EmailWorld::build_ready(&SITE).await;
    let card = world.add_company(HOTEL).await;
    world.write(&card).await;
    world.posts.writer.is_broken.store(true, Ordering::Relaxed);
    let desk = world.write(&card).await;
    assert_eq!(desk["email"]["state"], "ready");
    assert!(desk["email"]["problem"].is_string());
    assert!(!desk["email"]["text"].as_str().unwrap().is_empty());
    let new = world.add_company(("Oak Gym", "hi@oakgym.com")).await;
    assert_eq!(world.write(&new).await["email"]["state"], "failed");
}

#[tokio::test]
async fn stop_after_twenty() {
    let world = EmailWorld::build_ready(&SITE).await;
    for number in 0..20 {
        let address = format!("hello@hotel{number}.com");
        let card = world.add_company(("Hotel", &address)).await;
        world.write(&card).await;
    }
    let card = world.add_company(HOTEL).await;
    let answer = world.start(&card).await;
    assert_eq!(answer.status, StatusCode::PAYMENT_REQUIRED);
}
