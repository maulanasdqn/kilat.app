#[allow(dead_code)]
mod common;

use axum::http::StatusCode;
use common::job_world::{build_result, JobWorld};
use kilat_core::domain::port::JobRowSaver;
use kilat_core::domain::source_search::{DAILY_PRIORITY, PERSON_PRIORITY, SEARCH_TRIES};
use serde_json::{json, Value};

const PLACE: &str = "/searches?word=Coffee%20%20Grinder&country=us";

fn build_ads() -> Value {
    json!({ "script": [
        { "id": "1", "brand": "Harbor Roast", "title": "Grind fresh", "body": "A quiet mill" },
        { "id": "2", "brand": "Mill Lane", "title": "Coffee grinder", "body": "For the kitchen" },
    ]})
}

async fn start_word(app: &JobWorld, word: &str) -> (StatusCode, Value) {
    let body = json!({ "word": word, "country": "US" });
    app.send(("POST", "/searches"), body).await
}

#[tokio::test]
async fn save_ads_without_reader() {
    let world = JobWorld::build();
    let (status, view) = start_word(&world, "Coffee Grinder").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(view["sources"][0]["state"], "running");
    assert!(!view.to_string().contains("job"), "{view}");
    world.save_job(&world.list_jobs()[0], build_ads()).await;
    let (_, view) = world.send(("GET", PLACE), Value::Null).await;
    assert_eq!(
        (&view["ad_count"], &view["word"]),
        (&json!(2), &json!("coffee grinder"))
    );
    assert_eq!(view["sources"][0]["state"], "found");
    assert_eq!(view["sources"][0]["ad_count"], 2);
    let list = "/ads?q=coffee%20grinder&country=US";
    let (_, page) = world.send(("GET", list), Value::Null).await;
    assert_eq!(page["meta"]["total"], 2, "{page}");
    let (_, page) = world.send(("GET", "/ads?q=grinder"), Value::Null).await;
    assert_eq!(page["meta"]["total"], 1);
}

#[tokio::test]
async fn start_job_once() {
    let world = JobWorld::build();
    for text in ["coffee grinder", " Coffee  Grinder ", "COFFEE GRINDER"] {
        start_word(&world, text).await;
    }
    let jobs = world.list_jobs();
    assert_eq!(jobs.len(), 1);
    assert_eq!(
        (jobs[0].priority, jobs[0].max_retries),
        (PERSON_PRIORITY, SEARCH_TRIES)
    );
    world.save_job(&jobs[0], build_ads()).await;
    start_word(&world, "coffee grinder").await;
    assert_eq!(world.list_jobs().len(), 1);
    let (_, recent) = world.send(("GET", "/searches/recent"), Value::Null).await;
    assert_eq!(recent.as_array().map(Vec::len), Some(1));
}

#[tokio::test]
async fn show_source_that_fails() {
    let world = JobWorld::build();
    start_word(&world, "harbor.example").await;
    let jobs = world.list_jobs();
    assert_eq!(jobs.len(), 2);
    world.save_job(&jobs[0], build_ads()).await;
    let pause = world.saver.save_failure(&jobs[1], false).await;
    let pause = pause
        .expect("The failure did not save.")
        .unwrap_or_default();
    assert!((590..=600).contains(&pause.as_secs()), "{pause:?}");
    let place = "/searches?word=harbor.example&country=US";
    let (_, view) = world.send(("GET", place), Value::Null).await;
    assert_eq!((&view["ad_count"], &view["wider"]), (&json!(2), &json!([])));
    assert_eq!(view["sources"][1]["state"], "waiting");
    assert!(view["sources"][1]["next_try_at"].is_string());
    let saved = world.saver.save_failure(&jobs[1], true).await;
    assert!(saved.expect("The failure did not save.").is_none());
    let (_, view) = world.send(("GET", place), Value::Null).await;
    assert_eq!(view["sources"][1]["state"], "failed");
    assert_eq!(view["sources"][1]["has_next_day"], true);
    let (_, again) = world.send(("POST", "/collect/failed"), Value::Null).await;
    assert_eq!(again["started"], 1);
    assert_eq!(world.list_jobs()[2].priority, DAILY_PRIORITY);
}

#[tokio::test]
async fn reject_blocked_page() {
    let world = JobWorld::build();
    start_word(&world, "coffee grinder").await;
    let mut result = build_result(build_ads());
    result.blocked = true;
    let saved = world.saver.save_rows(&world.list_jobs()[0], &result).await;
    assert!(saved.is_err());
    let (_, view) = world.send(("GET", PLACE), Value::Null).await;
    assert_eq!(view["ad_count"], 0);
}

#[tokio::test]
async fn show_wider_words() {
    let world = JobWorld::build();
    let ads = json!([{ "source": "meta_ads", "source_url": "https://a.example/1",
        "title": "Coffee grinder", "countries": ["US"] }]);
    world.send(("POST", "/ads"), ads).await;
    start_word(&world, "left-handed coffee grinder").await;
    let empty = json!({ "script": [] });
    world.save_job(&world.list_jobs()[0], empty).await;
    let place = "/searches?word=left-handed%20coffee%20grinder&country=US";
    let (_, view) = world.send(("GET", place), Value::Null).await;
    assert_eq!(view["sources"][0]["state"], "empty");
    let wider = json!([{ "word": "coffee grinder", "ad_count": 1 },
        { "word": "grinder", "ad_count": 1 }]);
    assert_eq!(view["wider"], wider);
}

#[tokio::test]
async fn stop_words_at_limit() {
    let world = JobWorld::build();
    for number in 0..20 {
        let (status, _) = start_word(&world, &format!("word {number}")).await;
        assert_eq!(status, StatusCode::OK);
    }
    let (status, _) = start_word(&world, "one more").await;
    assert_eq!(status, StatusCode::PAYMENT_REQUIRED);
    assert_eq!(start_word(&world, "word 1").await.0, StatusCode::OK);
    assert_eq!(start_word(&world, "  ").await.0, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn send_word_of_buyers() {
    let world = JobWorld::build();
    for (word, part) in [("Tea", "gr%C3%BCner"), ("Teapot", "teapot")] {
        let body = json!({ "word": word, "country": "DE" });
        let (status, view) = world.send(("POST", "/searches"), body).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(view["word"], json!(word.to_lowercase()));
        assert_eq!(view["sources"][0]["state"], "running");
        let jobs = world.list_jobs();
        let request = serde_json::to_string(&jobs[jobs.len() - 1].request);
        let request = request.expect("The request is not JSON.");
        assert!(request.contains(part), "{request}");
    }
}

#[tokio::test]
async fn start_word_in_countries() {
    let world = JobWorld::build();
    let body = json!({ "word": "mug", "country": "US, GB,us" });
    let (status, view) = world.send(("POST", "/searches"), body).await;
    assert_eq!(status, StatusCode::OK);
    let codes: Vec<&Value> = view["countries"].as_array().map_or_else(Vec::new, |rows| {
        rows.iter().map(|country| &country["code"]).collect()
    });
    assert_eq!(codes, [&json!("US"), &json!("GB")]);
    let jobs = world.list_jobs();
    assert_eq!(jobs.len(), 2);
    world.save_job(&jobs[0], json!({ "script": [] })).await;
    let place = "/searches?word=mug&country=US,GB";
    let (_, view) = world.send(("GET", place), Value::Null).await;
    assert_eq!(view["sources"].as_array().map(Vec::len), Some(1));
    assert_eq!(view["sources"][0]["state"], "running");
    world.save_job(&jobs[1], build_ads()).await;
    let (_, view) = world.send(("GET", place), Value::Null).await;
    assert_eq!(view["sources"][0]["state"], "found");
    let (_, recent) = world.send(("GET", "/searches/recent"), Value::Null).await;
    assert_eq!(recent[0]["countries"].as_array().map(Vec::len), Some(2));
    for country in ["", "US,GB,DE,FR", "XX"] {
        let body = json!({ "word": "mug", "country": country });
        let (status, _) = world.send(("POST", "/searches"), body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{country}");
    }
}
