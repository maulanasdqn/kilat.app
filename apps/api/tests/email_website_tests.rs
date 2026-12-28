#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use common::email_world::{build_site, EmailWorld};
use common::fake_email::QUOTE;
use serde_json::{json, Value};

const SITE: [&str; 2] = [QUOTE, "Corner Bakery, 2 Pine Road, Salem, OR 97301"];
const BAKERY: (&str, &str) = ("Corner Bakery", "bakery@gmail.com");

async fn write(world: &EmailWorld, card: &Value, wish: Value) -> Value {
    let answer = world.run(card, (Method::POST, "/email"), wish).await;
    assert_eq!(answer.status, StatusCode::ACCEPTED, "{}", answer.json);
    world.wait(card).await
}

#[tokio::test]
async fn read_told_website() {
    let world = EmailWorld::build_ready(&SITE).await;
    let card = world.add_company(BAKERY).await;
    let desk = world.wait(&card).await;
    assert_eq!(
        (&desk["must_ask_website"], &desk["website"]),
        (&json!(true), &Value::Null)
    );
    for wish in [
        json!({}),
        json!({ "website": "gmail.com" }),
        json!({ "website": "hof.de" }),
    ] {
        let answer = world.run(&card, (Method::POST, "/email"), wish).await;
        assert_eq!(answer.status, StatusCode::BAD_REQUEST, "{}", answer.json);
    }
    let wish = json!({ "website": "https://cornerbakery.com/menu" });
    let desk = write(&world, &card, wish).await;
    assert_eq!(desk["email"]["state"], "ready", "{desk}");
    let reason = json!({ "text": QUOTE, "link": "https://cornerbakery.com" });
    assert_eq!(desk["email"]["reasons"], json!([reason]));
    assert_eq!(desk["must_ask_website"], false);
    assert_eq!(world.write(&card).await["website"], "cornerbakery.com");
}

#[tokio::test]
async fn write_with_no_website() {
    let world = EmailWorld::build_ready(&SITE).await;
    let card = world.add_company(BAKERY).await;
    let desk = write(&world, &card, json!({ "website": "" })).await;
    assert_eq!(desk["email"]["state"], "asking", "{desk}");
    assert_eq!(
        (&desk["website"], &desk["must_ask_website"]),
        (&Value::Null, &json!(false))
    );
    let desk = write(&world, &card, json!({ "is_in_us": true })).await;
    assert_eq!(desk["email"]["state"], "ready", "{desk}");
    assert_eq!(desk["email"]["reasons"], json!([]));
}

#[tokio::test]
async fn replace_wrong_website() {
    let world = EmailWorld::build_ready(&SITE).await;
    world.set_site(Some(json!({})));
    let card = world.add_company(BAKERY).await;
    let desk = write(&world, &card, json!({ "website": "cornerbakry.com" })).await;
    assert_eq!(desk["email"]["state"], "unread", "{desk}");
    assert_eq!(desk["website"], "cornerbakry.com");
    world.set_site(Some(build_site(&SITE)));
    let desk = write(&world, &card, json!({ "website": "cornerbakery.com" })).await;
    assert_eq!(desk["email"]["state"], "ready", "{desk}");
}

#[tokio::test]
async fn hold_own_words() {
    let world = EmailWorld::build_ready(&SITE).await;
    let card = world
        .add_company(("Fern Hotel", "hello@fernhotel.com"))
        .await;
    let desk = world.write(&card).await;
    let own = json!({ "subject": desk["email"]["subject"], "text": "Three bags for you?" });
    let desk = write(&world, &card, json!({ "words": own })).await;
    assert_eq!(desk["email"]["own_words"], own, "{desk}");
    assert_ne!(desk["email"]["text"], own["text"]);
    let desk = world.write(&card).await;
    assert_eq!(desk["email"]["own_words"], own, "{desk}");
    let saved = world.run(&card, (Method::PUT, "/email"), own.clone()).await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.json);
    let email = &saved.json["email"];
    assert_eq!(
        (&email["text"], &email["own_words"]),
        (&own["text"], &Value::Null)
    );
}

async fn save_website(world: &EmailWorld, card: &Value, website: &str) -> Value {
    let body = json!({ "website": website });
    let saved = world.run(card, (Method::PUT, ""), body).await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.json);
    saved.json
}

#[tokio::test]
async fn read_new_website() {
    let world = EmailWorld::build_ready(&SITE).await;
    let card = world
        .add_company(("Fern Hotel", "hello@fernhotel.com"))
        .await;
    assert_eq!(card["website"], "fernhotel.com");
    let desk = world.write(&card).await;
    assert_eq!(desk["email"]["reasons"][0]["link"], "https://fernhotel.com");
    let saved = save_website(&world, &card, "https://www.fern.com/rooms").await;
    assert_eq!(saved["website"], "www.fern.com");
    world.set_site(Some(json!({})));
    let failed = world.write(&card).await;
    assert_eq!(failed["email"]["state"], "ready", "{failed}");
    assert_eq!(failed["email"]["text"], desk["email"]["text"]);
    let problem = failed["email"]["problem"].as_str().unwrap();
    assert!(
        problem.starts_with("kilat could not read www.fern.com."),
        "{problem}"
    );
    world.set_site(Some(build_site(&SITE)));
    let desk = world.write(&card).await;
    assert_eq!(desk["email"]["reasons"][0]["link"], "https://www.fern.com");
    assert_eq!(desk["email"]["problem"], Value::Null);
}

#[tokio::test]
async fn read_place_again() {
    let world = EmailWorld::build_ready(&SITE).await;
    let card = world
        .add_company(("Fern Hotel", "hello@fernhotel.com"))
        .await;
    world.write(&card).await;
    save_website(&world, &card, "fern.com").await;
    world.set_site(Some(build_site(&[QUOTE])));
    let desk = world.write(&card).await;
    assert_eq!(desk["email"]["state"], "asking", "{desk}");
    save_website(&world, &card, "fern.de").await;
    let answer = world.start(&card).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST, "{}", answer.json);
    assert_eq!(world.wait(&card).await["is_abroad"], true);
    let saved = save_website(&world, &card, "").await;
    assert_eq!(saved["website"], Value::Null);
}
