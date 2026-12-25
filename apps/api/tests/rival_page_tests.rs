#[allow(dead_code)]
mod common;

use axum::http::StatusCode;
use chrono::{Duration, Utc};
use common::job_world::JobWorld;
use serde_json::{json, Value};

const PAGE: &str = "/brands/page?brand=harbor%20roast";

fn build_ad(id: usize, title: &str, days: i64) -> Value {
    let started = (Utc::now() - Duration::days(days)).timestamp();
    json!({ "id": id.to_string(), "brand": "Harbor Roast", "title": title,
        "body": title, "start_date": started })
}

async fn send_follow(world: &JobWorld) {
    let countries = json!({ "countries": ["US"] });
    world.send(("PUT", "/brand/countries"), countries).await;
    let follow = json!({ "brand": "Harbor Roast" });
    world.send(("POST", "/brands/followed"), follow).await;
}

async fn read_page(world: &JobWorld) -> Value {
    let (status, page) = world.send(("GET", PAGE), Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    page
}

#[tokio::test]
async fn show_rival_page() {
    let app = JobWorld::build();
    send_follow(&app).await;
    let titles = [
        ("A gift for dad", 1),
        ("The best gift", 2),
        ("Gifts for two", 3),
        ("Is your bag old?", 94),
        ("Is your cup cold?", 70),
        ("Why is it bitter?", 20),
    ];
    let ads = titles.into_iter().enumerate();
    let ads: Vec<Value> = ads
        .map(|(id, (title, days))| build_ad(id, title, days))
        .collect();
    app.save_job(&app.list_jobs()[0], json!({ "script": ads }))
        .await;
    let page = read_page(&app).await;
    assert_eq!(page["brand"], "Harbor Roast");
    assert_eq!(page["is_followed"], true);
    assert_eq!(page["look"]["state"], "new");
    assert_eq!(page["total"], 6);
    assert_eq!(page["has_all_ads"], true);
    let ads = &page["ads"];
    assert_eq!(ads["live_count"], 6);
    assert_eq!(ads["new"]["count"], 3);
    assert_eq!(ads["new"]["word"], json!({ "word": "gift", "count": 3 }));
    assert_eq!(ads["long"]["count"], 2);
    assert_eq!(ads["long"]["ads"][0]["title"], "Is your bag old?");
    let openings = ads["openings"].as_array().expect("The list is missing.");
    let names: Vec<&Value> = openings.iter().map(|row| &row["opening"]).collect();
    assert_eq!(names, ["offer", "question"]);
}

#[tokio::test]
async fn show_news_of_many() {
    let app = JobWorld::build();
    send_follow(&app).await;
    let job = app.list_jobs()[0].clone();
    let old = (0..510).map(|id| build_ad(id, &format!("Old cup number {id}"), 30));
    let new = (600..604).map(|id| build_ad(id, &format!("New cup number {id}"), 2));
    let ads: Vec<Value> = old.chain(new).collect();
    for part in ads.chunks(300) {
        app.save_job(&job, json!({ "script": part })).await;
    }
    let page = read_page(&app).await;
    assert_eq!(
        (&page["total"], &page["has_all_ads"]),
        (&json!(514), &json!(false))
    );
    assert_eq!(page["ads"]["new"]["count"], 4);
    assert_eq!(page["look"]["state"], "new");
}

#[tokio::test]
async fn show_first_look() {
    let app = JobWorld::build();
    send_follow(&app).await;
    let page = read_page(&app).await;
    assert_eq!(page["look"]["state"], "looking");
    assert_eq!((&page["total"], &page["shop"]), (&json!(0), &Value::Null));
}

#[tokio::test]
async fn reject_unknown_brand() {
    let app = JobWorld::build();
    let route = ("GET", "/brands/page?brand=Mill%20Lane");
    let (status, body) = app.send(route, Value::Null).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    let (status, _) = app.send(("GET", "/brands/page?brand="), Value::Null).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}
