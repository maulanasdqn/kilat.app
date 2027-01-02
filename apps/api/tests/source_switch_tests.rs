#[allow(dead_code)]
mod common;

use axum::http::StatusCode;
use common::job_world::JobWorld;
use serde_json::{json, Value};

const META_LINK: &str = "https://www.facebook.com/ads/library/?id=1234567890";
const GOOGLE_LINK: &str =
    "https://adstransparency.google.com/advertiser/AR123/creative/CR456?region=US";

async fn start_word(world: &JobWorld, text: &str) -> Value {
    let body = json!({ "word": text, "country": "US" });
    let (status, view) = world.send(("POST", "/searches"), body).await;
    assert_eq!(status, StatusCode::OK, "{view}");
    view
}

fn build_ads() -> Value {
    json!({ "script": [{ "id": "1", "brand": "Harbor Roast", "title": "harbor.example" }] })
}

#[tokio::test]
async fn find_with_one_source() {
    let world = JobWorld::build_closed("google");
    let view = start_word(&world, "harbor.example").await;
    assert_eq!(view["sources"][0]["state"], "running");
    assert_eq!(view["sources"][1]["state"], "closed");
    let jobs = world.list_jobs();
    assert_eq!(jobs.len(), 1);
    world.save_job(&jobs[0], build_ads()).await;
    let place = "/searches?word=harbor.example&country=US";
    let (_, view) = world.send(("GET", place), Value::Null).await;
    assert_eq!((&view["ad_count"], &view["wider"]), (&json!(1), &json!([])));
    let (status, page) = world.send(("GET", "/ads?country=US"), Value::Null).await;
    assert_eq!(
        (status, &page["meta"]["total"]),
        (StatusCode::OK, &json!(1))
    );
}

#[tokio::test]
async fn start_no_closed_read() {
    let world = JobWorld::build_closed("meta,google,shopify");
    let view = start_word(&world, "harbor.example").await;
    let shown = [&view["sources"][0]["state"], &view["sources"][1]["state"]];
    assert_eq!(shown, ["closed", "closed"]);
    for source in ["meta_ads", "google_ads", "shopify"] {
        let body = json!({ "source": source, "query": "harbor.example", "country": "US" });
        let (status, answer) = world.send(("POST", "/collect"), body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{answer}");
        assert!(answer.to_string().contains("This source is off"));
    }
    for link in [META_LINK, GOOGLE_LINK] {
        let body = json!({ "link": link });
        let (status, answer) = world.send(("POST", "/ads/added/links"), body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{answer}");
        assert!(answer.to_string().contains("Add a screenshot of the ad"));
    }
    assert!(world.list_jobs().is_empty());
}

#[tokio::test]
async fn show_waiting_shop() {
    let world = JobWorld::build_closed("shopify");
    let body = json!({ "domain": "harbor.example" });
    let (status, answer) = world.send(("POST", "/shops/tracked"), body).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{answer}");
    let (status, rows) = world.send(("GET", "/shops/waiting"), Value::Null).await;
    assert_eq!(
        (status, &rows[0]["state"]),
        (StatusCode::OK, &json!("slow"))
    );
    assert!(world.list_jobs().is_empty());
}
