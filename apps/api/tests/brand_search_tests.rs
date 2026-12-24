#[allow(dead_code)]
mod common;

use common::job_world::JobWorld;
use serde_json::{json, Value};

async fn send(world: &JobWorld, route: (&str, &str), body: Value) -> Value {
    world.send(route, body).await.1
}

async fn start_brand(world: &JobWorld) {
    let countries = json!({ "countries": ["US"] });
    send(world, ("PUT", "/brand/countries"), countries).await;
    let told = json!({ "name": "Northbeam", "offer": "Coffee beans" });
    send(world, ("POST", "/brand/told"), told).await;
}

#[tokio::test]
async fn find_new_brand_ads() {
    let ads = json!([
        { "id": "1", "brand": "Harbor Roast", "title": "Fresh coffee beans", "body": "Coffee beans" },
        { "id": "2", "brand": "Harbor Roast", "title": "Coffee beans gift", "body": "Coffee beans in a box" },
        { "id": "3", "brand": "Mill Lane", "title": "Coffee beans", "body": "Coffee beans" },
    ]);
    let app = JobWorld::build();
    start_brand(&app).await;
    let jobs = app.list_jobs();
    assert_eq!(jobs.len(), 1);
    app.save_job(&jobs[0], json!({ "script": ads })).await;
    let page = send(&app, ("GET", "/brand/ads"), Value::Null).await;
    assert_eq!(page["total"], 3, "{page}");
    assert_eq!(page["items"][0]["ad"]["countries"], json!(["US"]));
    let rivals = send(&app, ("GET", "/brand/rivals"), Value::Null).await;
    assert_eq!(rivals[0]["product_type"], "Coffee beans");
    let counts: i64 = rivals.as_array().map_or(0, |rows| {
        rows.iter().filter_map(|row| row["ad_count"].as_i64()).sum()
    });
    assert_eq!(counts, 3);
}

#[tokio::test]
async fn show_search_that_runs() {
    let app = JobWorld::build();
    assert_eq!(
        send(&app, ("GET", "/brand/search"), Value::Null).await,
        Value::Null
    );
    start_brand(&app).await;
    let search = send(&app, ("GET", "/brand/search"), Value::Null).await;
    assert_eq!(search["product_type"], "Coffee beans");
    assert_eq!(search["country"]["name"], "United States");
    assert_eq!(search["is_running"], true);
    app.save_job(&app.list_jobs()[0], json!({ "script": [] }))
        .await;
    let search = send(&app, ("GET", "/brand/search"), Value::Null).await;
    assert_eq!(search["is_running"], false);
}

#[tokio::test]
async fn find_brand_by_address() {
    let app = JobWorld::build();
    let ads = json!([{ "source": "meta_ads", "source_url": "https://a.example/1", "title": "Beans",
        "brand": "Harbor Roast", "landing_url": "https://www.harbor.example/beans" }]);
    send(&app, ("POST", "/ads"), ads).await;
    for address in ["https://harbor.example/", "mill-lane.example", "Pine"] {
        send(
            &app,
            ("POST", "/brands/followed"),
            json!({ "brand": address }),
        )
        .await;
    }
    let rows = send(&app, ("GET", "/brands/followed"), Value::Null).await;
    let rows = rows.as_array().cloned().unwrap_or_default();
    let mut names: Vec<_> = rows
        .iter()
        .filter_map(|row| row["brand"].as_str())
        .collect();
    names.sort_unstable();
    assert_eq!(names, ["Harbor Roast", "Mill Lane", "Pine"]);
}

#[tokio::test]
async fn find_ads_in_german() {
    let app = JobWorld::build();
    let countries = json!({ "countries": ["DE"] });
    send(&app, ("PUT", "/brand/countries"), countries).await;
    let told = json!({ "name": "Northbeam", "offer": "Coffee beans" });
    send(&app, ("POST", "/brand/told"), told).await;
    let jobs = app.list_jobs();
    assert!(jobs.len() == 1 && jobs[0].request.to_string().contains("kaffeebohnen"));
    let ads = json!([{ "id": "1", "brand": "Kaffeewerk", "title": "Frische Kaffeebohnen",
        "body": "Aus Hamburg" }]);
    app.save_job(&jobs[0], json!({ "script": ads })).await;
    let page = send(&app, ("GET", "/brand/ads"), Value::Null).await;
    assert_eq!(page["total"], 1, "{page}");
    let found = send(&app, ("GET", "/ads?q=Coffee%20beans"), Value::Null).await;
    assert_eq!(found["pagination"]["total"], 1, "{found}");
}
