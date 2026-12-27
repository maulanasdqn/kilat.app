#[allow(dead_code)]
mod common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;

use common::{
    build_job_app, build_marketing_state, read_json_body, test_tenant, MockJobRepository,
    MockTenantRepository,
};
use kilat_core::adapter::memory::MemoryMailer;
use kilat_core::domain::brand_voice::{BrandReader, BrandVoice};
use kilat_core::domain::error::DomainError;
use serde_json::{json, Value};
use tower::ServiceExt;
use uuid::Uuid;

#[derive(Default)]
struct FakeReader {
    texts: Mutex<Vec<String>>,
    has_failure: bool,
}

#[async_trait]
impl BrandReader for FakeReader {
    async fn read_voice(&self, _: Uuid, site_text: &str) -> Result<BrandVoice, DomainError> {
        self.texts.lock().unwrap().push(site_text.to_string());
        if self.has_failure {
            return Err(DomainError::Upstream("The model is offline.".into()));
        }
        Ok(BrandVoice {
            buyers: "People who make coffee at home".into(),
            tone: "Friendly and practical".into(),
            search_words: vec!["Budget app".into(), "Receipt scanner".into()],
            price: "$4.99 a month".into(),
            example: "Scan a receipt in five seconds".into(),
            way_to_buy: "Get the app".into(),
            facts: vec!["All of it for one price".into()],
        })
    }
}

fn build_world(reader: &Arc<FakeReader>) -> Router {
    build_site_world(reader, &build_shop_site())
}

fn build_shop_site() -> Value {
    json!({ "script": {
        "name": "Northbeam", "description": "Fresh coffee beans", "language": "en",
        "texts": ["Brew better coffee at home", "maya@northbeam.example"],
        "products": [{ "title": "Whole bean coffee", "type": null }]
    }})
}

fn build_app_site() -> Value {
    json!({ "script": {
        "name": "Tally Jar", "description": "A private budget app for iPhone", "language": "en",
        "texts": ["All of it for $4.99 a month"], "products": []
    }})
}

fn build_site_world(reader: &Arc<FakeReader>, site: &Value) -> Router {
    let mut marketing = build_marketing_state();
    marketing.brand_state.reader = Some(reader.clone());
    let accounts = common::account_world::build_accounts(Arc::new(MemoryMailer::default()), None);
    let tenants = Arc::new(MockTenantRepository::with_tenant(test_tenant()));
    let jobs = Arc::new(MockJobRepository::build_finished(site.clone()));
    build_job_app(jobs, (tenants, marketing, accounts))
}

async fn find_brand(app: &Router) -> Value {
    let request = Request::builder()
        .uri("/api/v1/brand")
        .header("x-api-key", "sk_test_key_123")
        .body(Body::empty())
        .expect("The request is not valid.");
    let response = app.clone().oneshot(request).await;
    read_json_body(response.expect("The app did not answer.").into_body()).await
}

async fn read_site(app: &Router, address: &str) -> Value {
    let request = Request::builder()
        .method("POST")
        .uri("/api/v1/brand/site")
        .header("x-api-key", "sk_test_key_123")
        .header("content-type", "application/json")
        .body(Body::from(json!({ "address": address }).to_string()))
        .expect("The request is not valid.");
    let response = app.clone().oneshot(request).await;
    let response = response.expect("The app did not answer.");
    assert_eq!(response.status(), StatusCode::OK);
    read_json_body(response.into_body()).await
}

#[tokio::test]
async fn read_site_voice_once() {
    let reader = Arc::new(FakeReader::default());
    let app = build_world(&reader);
    let brand = read_site(&app, "northbeam.example").await;
    assert_eq!(brand["buyers"], "People who make coffee at home");
    assert_eq!(brand["tone"], "Friendly and practical");
    let brand = read_site(&app, "https://northbeam.example/about").await;
    assert_eq!(brand["tone"], "Friendly and practical");
    let texts = reader.texts.lock().unwrap();
    assert_eq!(texts.len(), 1);
    assert!(texts[0].contains("Brew better coffee at home"));
    assert!(!texts[0].contains('@'));
}

#[tokio::test]
async fn stop_reads_at_limit() {
    let reader = Arc::new(FakeReader::default());
    let app = build_world(&reader);
    for address in ["one.example", "two.example"] {
        assert_eq!(
            read_site(&app, address).await["tone"],
            "Friendly and practical"
        );
    }
    let brand = read_site(&app, "three.example").await;
    assert_eq!(
        (&brand["tone"], &brand["step"]),
        (&json!(""), &json!("check"))
    );
    assert_eq!(reader.texts.lock().unwrap().len(), 2);
}

#[tokio::test]
async fn open_setup_after_failure() {
    let reader = Arc::new(FakeReader {
        has_failure: true,
        ..FakeReader::default()
    });
    let app = build_world(&reader);
    let brand = read_site(&app, "northbeam.example").await;
    assert_eq!(
        (&brand["name"], &brand["buyers"]),
        (&json!("Northbeam"), &json!(""))
    );
    assert_eq!(brand["product_types"], json!(["Coffee beans"]));
}

#[tokio::test]
async fn save_site_after_exit() {
    let reader = Arc::new(FakeReader::default());
    let app = build_world(&reader);
    let read = read_site(&app, "northbeam.example");
    let left = tokio::time::timeout(Duration::from_millis(20), read).await;
    assert!(left.is_err(), "The read ended before the reader left.");
    let mut brand = find_brand(&app).await;
    assert_eq!(brand["site_read"]["is_running"], true);
    assert_eq!(brand["site_read"]["address"], "northbeam.example");
    for _ in 0..40 {
        if brand["step"] == "check" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
        brand = find_brand(&app).await;
    }
    assert_eq!(
        (&brand["name"], &brand["site_read"]),
        (&json!("Northbeam"), &Value::Null)
    );
}

#[tokio::test]
async fn read_service_words() {
    let reader = Arc::new(FakeReader::default());
    let app = build_site_world(&reader, &build_app_site());
    let brand = read_site(&app, "tallyjar.example").await;
    assert_eq!(
        (&brand["is_service"], &brand["product_types"]),
        (&json!(true), &json!(["Budget app", "Receipt scanner"]))
    );
    let facts = json!({
        "way_to_buy": "Get the app", "price": "$4.99 a month",
        "others": ["All of it for one price"], "links": [],
    });
    assert_eq!(brand["facts"], facts);
}

#[tokio::test]
async fn hide_words_for_goods() {
    let reader = Arc::new(FakeReader::default());
    let app = build_world(&reader);
    let brand = read_site(&app, "northbeam.example").await;
    assert_eq!(
        (&brand["is_service"], &brand["product_types"]),
        (&json!(false), &json!(["Coffee beans"]))
    );
    assert_eq!(brand["facts"]["others"], json!([]));
}
