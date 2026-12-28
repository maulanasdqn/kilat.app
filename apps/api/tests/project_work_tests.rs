#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use chrono::{DateTime, Duration, NaiveDate, Utc};
use common::project_world::{read_text, ProjectWorld, OWNER};
use kilat_api::http::marketing::post_letters::send_daily_mails;
use kilat_api::http::projects::work_mails::send_work_mails;
use kilat_core::domain::mail_port::Mail;
use serde_json::{json, Value};

const MIA: &str = "mia@example.com";
const WORK: &str = "/projects/work?time_zone=UTC";

struct WorkWorld {
    world: ProjectWorld,
    mia: String,
    mia_id: Value,
}

impl WorkWorld {
    async fn build() -> Self {
        let world = ProjectWorld::build().await;
        let accounts = &world.accounts;
        accounts.accept_email_link(OWNER, world.get_owner()).await;
        let mia = accounts.create_person_session(MIA).await;
        accounts.accept_email_link(MIA, &mia).await;
        accounts.people.join_workspace((MIA, OWNER));
        let zone = json!({ "time_zone": "UTC" });
        let saved = world.send((Method::POST, "/plan/zone"), zone).await;
        assert_eq!(saved.status, StatusCode::NO_CONTENT);
        let board = world.run(Method::GET, ("", Value::Null)).await;
        let people = board["people"].as_array().unwrap();
        let found = people.iter().find(|person| person["email"] == MIA);
        let mia_id = found.unwrap()["id"].clone();
        Self { world, mia, mia_id }
    }

    async fn add_card(&self, (title, days): (&str, i64), person_id: Value) -> Value {
        let body = json!({
            "title": title, "status_id": self.world.get_status(1), "value": 360_000,
            "day": build_day(days), "person_id": person_id,
        });
        self.world.run(Method::POST, ("/cards", body)).await
    }

    async fn update(&self, card: &Value, body: Value) {
        let end = format!("/cards/{}", read_text(&card["id"]));
        self.world.run(Method::PUT, (&end, body)).await;
    }

    async fn write_note(&self, card: &Value, text: &str) -> Value {
        let end = format!("/cards/{}/events", read_text(&card["id"]));
        let body = json!({ "text": text });
        self.world.run(Method::POST, (&end, body)).await
    }

    async fn load(&self) -> Value {
        self.world.send((Method::GET, WORK), Value::Null).await.json
    }

    async fn send_mia(&self, call: (Method, &str)) -> Value {
        let accounts = &self.world.accounts;
        let answer = accounts.send(call, Some(&self.mia), Value::Null).await;
        assert!(answer.status.is_success(), "{}", answer.json);
        answer.json
    }

    async fn open_card(&self, card: &Value) {
        let project_id = read_text(&card["project_id"]);
        let path = format!(
            "/projects/{project_id}/cards/{}/news",
            read_text(&card["id"])
        );
        self.send_mia((Method::DELETE, &path)).await;
    }

    async fn list_mails(&self, minutes: i64) -> Vec<Mail> {
        let accounts = &self.world.accounts;
        let count = accounts.mailer.list_mails().len();
        let now = Utc::now() + Duration::minutes(minutes);
        send_work_mails(&accounts.state, now).await.unwrap();
        accounts.mailer.list_mails().split_off(count)
    }

    async fn list_daily(&self, days: i64) -> Vec<Mail> {
        let accounts = &self.world.accounts;
        let count = accounts.mailer.list_mails().len();
        send_daily_mails(&accounts.state, build_morning(days))
            .await
            .unwrap();
        accounts.mailer.list_mails().split_off(count)
    }
}

fn build_day(days: i64) -> NaiveDate {
    (Utc::now() + Duration::days(days)).date_naive()
}

fn build_morning(days: i64) -> DateTime<Utc> {
    build_day(days).and_hms_opt(8, 30, 0).unwrap().and_utc()
}

fn list_titles(rows: &Value) -> Vec<&str> {
    let rows = rows.as_array().unwrap().iter();
    rows.map(|row| read_text(&row["title"])).collect()
}

#[tokio::test]
async fn list_cards_of_person() {
    let world = WorkWorld::build().await;
    let mia_id = world.mia_id.clone();
    let late = world.add_card(("Harbor View Inn", -2), Value::Null).await;
    world.add_card(("Fern Hotel", 0), mia_id.clone()).await;
    world.add_card(("Later Inn", 1), mia_id.clone()).await;
    let won = world.add_card(("Won Inn", 0), mia_id).await;
    let end = format!("/cards/{}/place", read_text(&won["id"]));
    let turn = json!({ "status_id": world.world.get_status(4), "place": 0 });
    world.world.run(Method::PUT, (&end, turn)).await;
    let own = world.load().await;
    assert_eq!(list_titles(&own["cards"]), ["Harbor View Inn"]);
    assert_eq!(own["cards"][0]["days_late"], 2);
    let detail = "You emailed them today, $3,600";
    assert_eq!(own["cards"][0]["detail"], detail);
    let seen = world.send_mia((Method::GET, WORK)).await;
    assert_eq!(list_titles(&seen["cards"]), ["Fern Hotel"]);
    world.update(&late, json!({ "day": null })).await;
    assert_eq!(world.load().await["cards"], json!([]));
    let shelf = json!({ "is_archived": true });
    world.world.run(Method::PUT, ("/archive", shelf)).await;
    let seen = world.send_mia((Method::GET, WORK)).await;
    assert_eq!(seen, json!({ "cards": [], "news": [], "emails": [] }));
}

#[tokio::test]
async fn show_news_of_team() {
    let world = WorkWorld::build().await;
    let card = world.add_card(("Pine Coworking", 9), Value::Null).await;
    world.write_note(&card, "Nobody has this card").await;
    let load = async || world.send_mia((Method::GET, WORK)).await["news"].clone();
    assert_eq!(load().await, json!([]));
    world
        .update(&card, json!({ "person_id": world.mia_id }))
        .await;
    let note = world.write_note(&card, "Can we send the sample?").await;
    let news = load().await;
    assert_eq!(list_titles(&news), ["Pine Coworking"; 2]);
    assert_eq!(
        (&news[0]["kind"], &news[1]["kind"]),
        (&json!("note"), &json!("given"))
    );
    assert_eq!(news[0]["text"], "Can we send the sample?");
    assert_eq!(news[1]["from"], OWNER);
    assert_eq!(world.load().await["news"], json!([]));
    let end = format!(
        "/cards/{}/events/{}",
        read_text(&card["id"]),
        read_text(&note["id"])
    );
    world.world.run(Method::DELETE, (&end, Value::Null)).await;
    assert_eq!(load().await.as_array().unwrap().len(), 1);
    world.open_card(&card).await;
    assert_eq!(load().await, json!([]));
    world.write_note(&card, "One more").await;
    world.update(&card, json!({ "person_id": null })).await;
    assert_eq!(load().await, json!([]));
}

#[tokio::test]
async fn send_mail_about_work() {
    let world = WorkWorld::build().await;
    let owner_id = world.world.run(Method::GET, ("", Value::Null)).await["people"][0]["id"].clone();
    world.add_card(("Own Inn", 1), owner_id).await;
    let mia_id = world.mia_id.clone();
    world.add_card(("Pine Coworking", 1), mia_id.clone()).await;
    let opened = world.add_card(("Fern Hotel", 1), mia_id.clone()).await;
    world.open_card(&opened).await;
    assert_eq!(world.list_mails(9).await, []);
    let mails = world.list_mails(11).await;
    assert_eq!(mails.len(), 1);
    assert_eq!(mails[0].to, MIA);
    assert_eq!(mails[0].subject, "Pine Coworking is yours now");
    assert!(mails[0]
        .text
        .contains("mara@example.com gave you this company in Sales"));
    assert_eq!(world.list_mails(12).await, []);
    for title in ["One Inn", "Two Inn"] {
        world.add_card((title, 1), mia_id.clone()).await;
    }
    let mails = world.list_mails(11).await;
    let subjects: Vec<&str> = mails.iter().map(|mail| mail.subject.as_str()).collect();
    assert_eq!(subjects, ["One Inn and 1 more are yours now"]);
    let stop = json!({ "kind": "work", "is_on": false });
    let accounts = &world.world.accounts;
    let call = (Method::PUT, "/account/mails");
    let saved = accounts.send(call, Some(&world.mia), stop).await;
    assert_eq!(saved.json["has_mail"], json!(true));
    world.add_card(("Three Inn", 1), mia_id).await;
    assert_eq!(world.list_mails(11).await, []);
}

#[tokio::test]
async fn send_due_cards_once() {
    let world = WorkWorld::build().await;
    world.add_card(("Harbor View Inn", 1), Value::Null).await;
    let mails = world.list_daily(1).await;
    assert_eq!(mails.len(), 1);
    assert_eq!(mails[0].to, OWNER);
    assert_eq!(mails[0].subject, "Harbor View Inn needs you today");
    assert_eq!(world.list_daily(2).await, []);
    world.add_card(("Fern Hotel", 3), Value::Null).await;
    let mails = world.list_daily(3).await;
    assert!(mails[0].text.contains("2 days late"), "{}", mails[0].text);
    assert_eq!(world.list_daily(4).await, []);
}
