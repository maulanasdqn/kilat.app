#[allow(dead_code)]
mod common;

use axum::http::StatusCode;
use chrono::{Duration, Utc};
use common::job_world::JobWorld;
use serde_json::{json, Value};

async fn send(world: &JobWorld, route: (&str, &str), body: Value) -> Value {
    world.send(route, body).await.1
}

async fn start_brand(world: &JobWorld) {
    let countries = json!({ "countries": ["US", "DE"] });
    send(world, ("PUT", "/brand/countries"), countries).await;
    let told = json!({ "name": "Northbeam", "offer": "Coffee beans" });
    send(world, ("POST", "/brand/told"), told).await;
}

fn build_ad(id: &str, brand: &str, days: i64) -> Value {
    let started = (Utc::now() - Duration::days(days)).timestamp();
    json!({ "id": id, "brand": brand, "title": "Coffee beans", "body": "Coffee beans",
        "start_date": started })
}

#[tokio::test]
async fn start_followed_brand() {
    let app = JobWorld::build();
    start_brand(&app).await;
    assert_eq!(app.list_jobs().len(), 2);
    let follow = json!({ "brand": "Harbor Roast" });
    send(&app, ("POST", "/brands/followed"), follow).await;
    let week = send(&app, ("GET", "/brand/week"), Value::Null).await;
    assert_eq!(week["brands"]["rows"][0]["state"], "looking");
    assert_eq!(week["is_looking"], true);
    let jobs = app.list_jobs();
    assert_eq!(jobs.len(), 4);
    for job in [&jobs[0], &jobs[1], &jobs[3]] {
        app.save_job(job, json!({ "script": [] })).await;
    }
    let ads = json!([
        build_ad("1", "Harbor Roast", 40),
        build_ad("2", "Harbor Hotel", 1)
    ]);
    app.save_job(&jobs[2], json!({ "script": ads })).await;
    let week = send(&app, ("GET", "/brand/week"), Value::Null).await;
    let row = &week["brands"]["rows"][0];
    assert_eq!(
        (&row["state"], &row["ad"]["brand"]),
        (&json!("quiet"), &json!("Harbor Roast"))
    );
    assert!(week["brands"]["looked_at"].is_string());
    assert_eq!(week["is_looking"], false);
    let all = send(&app, ("GET", "/ads"), Value::Null).await;
    assert_eq!(all["pagination"]["total"], 1, "{all}");
}

#[tokio::test]
async fn hide_todays_words() {
    let app = JobWorld::build();
    start_brand(&app).await;
    let done = send(&app, ("POST", "/collect/brands"), Value::Null).await;
    assert_eq!(done, json!({ "started": 0, "left": 0 }));
    let jobs = app.list_jobs().len();
    assert_eq!(jobs, 2);
}

#[tokio::test]
async fn start_daily_parts() {
    let app = JobWorld::build();
    for brand in ["Harbor Roast", "Mill Lane"] {
        let follow = json!({ "brand": brand });
        send(&app, ("POST", "/brands/followed"), follow).await;
    }
    assert!(app.list_jobs().is_empty());
    let countries = json!({ "countries": ["US"] });
    send(&app, ("PUT", "/brand/countries"), countries).await;
    let part = ("POST", "/collect/brands?limit=1");
    let first = send(&app, part, Value::Null).await;
    assert_eq!(first, json!({ "started": 1, "left": 1 }));
    let last = send(&app, part, Value::Null).await;
    assert_eq!(last, json!({ "started": 1, "left": 0 }));
    let jobs = app.list_jobs();
    assert!(jobs.len() == 2 && jobs.iter().all(|job| job.priority == 1));
}

#[tokio::test]
async fn show_new_ads() {
    let app = JobWorld::build();
    start_brand(&app).await;
    let ads = json!([build_ad("1", "Fern", 2), build_ad("2", "Oak", 30)]);
    app.save_job(&app.list_jobs()[0], json!({ "script": ads }))
        .await;
    let (status, week) = app.send(("GET", "/brand/week"), Value::Null).await;
    assert_eq!(status, StatusCode::OK);
    let products = &week["products"];
    assert_eq!(
        (&products["total"], &products["product_type"]),
        (&json!(1), &json!("Coffee beans"))
    );
    assert!(products["looked_at"].is_string() && week["failed_since"].is_null());
}

#[tokio::test]
async fn reject_long_name() {
    let app = JobWorld::build();
    start_brand(&app).await;
    let follow = json!({ "brand": "a".repeat(101) });
    send(&app, ("POST", "/brands/followed"), follow).await;
    assert_eq!(app.list_jobs().len(), 2);
    let part = send(&app, ("POST", "/collect/brands"), Value::Null).await;
    assert_eq!(part, json!({ "started": 0, "left": 0 }));
}
