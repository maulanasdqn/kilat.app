#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use axum::http::{Method, StatusCode};
use chrono::{Duration, Utc};
use common::account_world::{AccountWorld, Answer};
use common::credit_world::CreditWorld;
use kilat_core::domain::brand_wait::BrandWait;
use serde_json::{json, Value};
use uuid::Uuid;

const BRANDS: &str = "/account/brands";
const CHOICE: &str = "/account/brands/choice";
const PLAN: &str = "/credits";

struct ChoiceWorld {
    world: CreditWorld,
    ids: Vec<Uuid>,
}

impl ChoiceWorld {
    async fn build(count: usize, is_today: bool) -> Self {
        let world = CreditWorld::build(500).await;
        let mut own = Self {
            world,
            ids: Vec::new(),
        };
        own.save_name("Brand 1").await;
        let choice = json!({ "plan": "pro", "is_today": is_today });
        own.send("/credits/checkout", choice).await;
        let first = own.world.load(BRANDS).await["brands"][0]["id"].clone();
        for index in 2..=count {
            assert_eq!(
                own.send(BRANDS, Value::Null).await.status,
                StatusCode::CREATED
            );
            own.save_name(&format!("Brand {index}")).await;
            own.open(&first).await;
        }
        let brands = own.world.load(BRANDS).await["brands"].clone();
        let brands = brands.as_array().unwrap();
        own.ids = brands
            .iter()
            .map(|row| row["id"].as_str().unwrap().parse().unwrap())
            .collect();
        own
    }

    async fn send(&self, path: &str, body: Value) -> Answer {
        self.world.posts.send((Method::POST, path), body).await
    }

    async fn open(&self, id: &Value) {
        let path = format!("{BRANDS}/{}/open", id.as_str().unwrap());
        assert_eq!(self.send(&path, Value::Null).await.status, StatusCode::OK);
    }

    async fn save_name(&self, name: &str) {
        let body = json!({
            "step": "done", "name": name, "offer": "Coffee", "product_types": ["Coffee beans"],
        });
        let answer = self.world.posts.send((Method::PUT, "/brand"), body).await;
        assert!(answer.status.is_success(), "{}", answer.json);
    }

    async fn move_to(&self, plan: &str) {
        let wanted = self.world.load(&format!("/credits/move?plan={plan}")).await;
        let moved = self.send("/credits/move", wanted).await;
        assert_eq!(moved.status, StatusCode::NO_CONTENT, "{}", moved.json);
    }

    async fn read_choice(&self) -> Answer {
        let call = (Method::GET, CHOICE);
        self.world.posts.send(call, Value::Null).await
    }

    async fn list_waits(&self) -> Vec<Value> {
        let page = self.world.load(BRANDS).await;
        let brands = page["brands"].as_array().unwrap().clone();
        brands.into_iter().map(|row| row["wait"].clone()).collect()
    }

    async fn start_wait(&self, index: usize, hours: i64) {
        let now = Utc::now();
        let wait = BrandWait {
            id: self.ids[index],
            waits_from: Some(now - Duration::hours(hours)),
        };
        let waits = &self.world.billing.waits;
        waits.save_brand_waits(&[wait], now).await.unwrap();
    }
}

#[tokio::test]
async fn select_brand_for_starter() {
    let own = ChoiceWorld::build(3, true).await;
    assert_eq!(own.read_choice().await.status, StatusCode::NOT_FOUND);
    own.move_to("starter").await;
    let page = own.read_choice().await;
    assert_eq!(page.status, StatusCode::OK, "{}", page.json);
    assert_eq!(
        (
            &page.json["plan"],
            &page.json["max"],
            &page.json["old_plan"]
        ),
        (&json!("starter"), &json!(1), &json!("pro"))
    );
    let day = page.json["last_day"].clone();
    assert!(day.is_string());
    assert_eq!(page.json["brands"][0]["is_chosen"], true);
    let missing = own.send(CHOICE, json!({ "id": Uuid::new_v4() })).await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    let saved = own.send(CHOICE, json!({ "id": own.ids[1] })).await;
    assert_eq!(saved.status, StatusCode::NO_CONTENT, "{}", saved.json);
    let wait = json!({ "day": day, "has_started": false });
    assert_eq!(own.list_waits().await, [wait.clone(), Value::Null, wait]);
    assert_eq!(own.world.load(BRANDS).await["can_choose"], true);
    assert_eq!(own.world.load(PLAN).await["plan"], "pro");
    own.move_to("pro").await;
    assert_eq!(
        own.list_waits().await,
        [Value::Null, Value::Null, Value::Null]
    );
    assert_eq!(own.read_choice().await.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn list_brands_in_trial() {
    let own = ChoiceWorld::build(2, false).await;
    own.move_to("starter").await;
    let page = own.read_choice().await.json;
    assert_eq!(page["old_plan"], "pro");
    assert!(page["last_day"].is_string());
    assert_eq!(own.list_waits().await[1]["has_started"], false);
}

#[tokio::test]
async fn stop_posts_of_waiting() {
    let own = ChoiceWorld::build(2, true).await;
    own.move_to("starter").await;
    own.start_wait(1, 2).await;
    let page = own.read_choice().await.json;
    assert_eq!(page["last_day"], Value::Null);
    let first = &page["brands"][0];
    assert_eq!((&first["posts"], &first["planned"]), (&json!(0), &json!(0)));
    own.open(&json!(own.ids[1])).await;
    let account = own.world.load("/account").await;
    let limit = json!({ "plan": "starter", "brands": 1 });
    assert_eq!(account["is_waiting"], true);
    assert_eq!(account["limit"], limit);
    let body = json!({ "ad_id": own.world.posts.accounts.ad.id });
    let refused = own.send("/posts", body.clone()).await;
    assert_eq!(
        refused.status,
        StatusCode::PAYMENT_REQUIRED,
        "{}",
        refused.json
    );
    own.world.load("/posts").await;
    own.world.load("/brand").await;
    own.open(&json!(own.ids[0])).await;
    assert_eq!(own.world.load(BRANDS).await["limit"], limit);
    assert_eq!(own.world.load("/account").await["limit"], Value::Null);
    let written = own.send("/posts", body).await;
    assert_ne!(written.status, StatusCode::PAYMENT_REQUIRED);
}

#[tokio::test]
async fn open_free_brand() {
    let own = ChoiceWorld::build(2, true).await;
    own.move_to("starter").await;
    own.open(&json!(own.ids[1])).await;
    own.start_wait(1, 0).await;
    let is_new = |account: &Value| {
        (
            account["has_new_brand"] == true,
            account["is_waiting"] == true,
        )
    };
    let account = own.world.load("/account").await;
    assert_eq!(is_new(&account), (true, false));
    let account = own.world.load("/account").await;
    assert_eq!(is_new(&account), (false, false));
    own.open(&json!(own.ids[1])).await;
    let account = own.world.load("/account").await;
    assert_eq!(is_new(&account), (false, true));
}

#[tokio::test]
async fn open_next_after_removal() {
    let own = ChoiceWorld::build(2, true).await;
    own.move_to("starter").await;
    own.start_wait(1, 30).await;
    assert_eq!(own.read_choice().await.status, StatusCode::NOT_FOUND);
    assert_eq!(own.world.load(BRANDS).await["can_choose"], false);
    let path = format!("{BRANDS}/{}/remove", own.ids[0]);
    let removed = own.send(&path, Value::Null).await;
    assert_eq!(removed.status, StatusCode::OK, "{}", removed.json);
    let page = own.world.load(BRANDS).await;
    assert_eq!(page["brands"][0]["id"], json!(own.ids[1]));
}

#[tokio::test]
async fn hide_choice_from_visitor() {
    let others = AccountWorld::build().await;
    let visitor = others.send((Method::GET, CHOICE), None, Value::Null).await;
    assert_eq!(visitor.status, StatusCode::UNAUTHORIZED);
    let cookie = others.create_person_session("ana@example.com").await;
    let page = others.send((Method::GET, CHOICE), Some(&cookie), Value::Null);
    assert_eq!(page.await.status, StatusCode::NOT_FOUND);
}
