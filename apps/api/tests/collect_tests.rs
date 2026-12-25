#[allow(dead_code)]
mod common;

use axum::http::StatusCode;
use common::job_world::JobWorld;
use kilat_core::domain::source_search::{DAILY_PRIORITY, PERSON_PRIORITY};
use serde_json::{json, Value};

fn build_body(is_daily: bool) -> Value {
    json!({ "source": "meta_ads", "query": "Skincare", "country": "us", "is_daily": is_daily })
}

#[tokio::test]
async fn answer_before_job_ends() {
    let world = JobWorld::build();
    let (status, view) = world.send(("POST", "/collect"), build_body(false)).await;
    assert_eq!(status, StatusCode::ACCEPTED);
    assert_eq!(
        (&view["state"], &view["row_count"]),
        (&json!("running"), &json!(0))
    );
    let ads = json!({ "script": [{ "id": "1", "brand": "Glow", "title": "Serum" }] });
    world.save_job(&world.list_jobs()[0], ads).await;
    let place = "/collect?source=meta_ads&query=skincare&country=US";
    let (_, view) = world.send(("GET", place), Value::Null).await;
    assert_eq!(
        (&view["state"], &view["row_count"]),
        (&json!("found"), &json!(1))
    );
    let missing = "/collect?source=meta_ads&query=tea&country=US";
    let (status, _) = world.send(("GET", missing), Value::Null).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn start_person_before_daily() {
    let world = JobWorld::build();
    world.send(("POST", "/collect"), build_body(true)).await;
    world.send(("POST", "/collect"), build_body(true)).await;
    assert_eq!(world.list_jobs().len(), 1);
    world.send(("POST", "/collect"), build_body(false)).await;
    let jobs = world.list_jobs();
    let priorities: Vec<i16> = jobs.iter().map(|job| job.priority).collect();
    assert_eq!(priorities, [DAILY_PRIORITY, PERSON_PRIORITY]);
    let ads = json!({ "script": [{ "id": "1", "brand": "Glow", "title": "Serum" }] });
    world.save_job(&jobs[0], ads).await;
    let (_, page) = world.send(("GET", "/ads"), Value::Null).await;
    assert_eq!(page["pagination"]["total"], 0);
}

#[tokio::test]
async fn reject_source_without_word() {
    let world = JobWorld::build();
    let body = json!({ "source": "meta_ads", "query": " " });
    let (status, _) = world.send(("POST", "/collect"), body).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(world.list_jobs().is_empty());
}

#[tokio::test]
async fn save_all_shop_products() {
    let app = JobWorld::build();
    let body = json!({ "source": "shopify", "query": "big.com" });
    app.send(("POST", "/collect"), body).await;
    let rows: Vec<Value> = (1..=1_000)
        .map(|rank| {
            let url = format!("https://big.com/products/{rank}");
            json!({ "title": format!("Mug no. {rank}"), "url": url, "price": "14.00", "rank": rank })
        })
        .collect();
    let shop = json!({ "domain": "big.com", "name": "Big", "currency": "USD" });
    let found = json!({ "script": { "shop": shop, "products": rows } });
    app.save_job(&app.list_jobs()[0], found).await;
    let shop = app.shops.find_shop_domain(app.tenant_id, "big.com");
    let shop = shop.await.expect("The shop did not load.");
    let shop = shop.expect("The shop is not here.");
    let path = format!("/shops/{}/products", shop.id);
    let (_, page) = app.send(("GET", &path), Value::Null).await;
    assert_eq!(page["pagination"]["total"], 1_000);
}
