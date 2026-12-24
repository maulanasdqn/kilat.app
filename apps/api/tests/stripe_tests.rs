#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use std::sync::{Arc, Mutex};

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Json, Router};
use chrono::{DateTime, Duration, SubsecRound, Utc};
use common::credit_world::build_prices;
use kilat_core::adapter::memory::{MemoryBillingRepository, MemoryCreditRepository};
use kilat_core::adapter::stripe::{build_signature, StripeConfig, StripePrices, StripeProvider};
use kilat_core::application::billing_service::BillingService;
use kilat_core::domain::credit::{CreditRepository, PlanKind};
use kilat_core::domain::error::DomainError;
use serde_json::{json, Value};
use uuid::Uuid;

const SECRET: &str = "whsec_test";

#[derive(Default)]
struct FakeStripe {
    row: Mutex<Value>,
    calls: Mutex<Vec<(String, String)>>,
    is_card_refused: Mutex<bool>,
}

struct StripeWorld {
    stripe: Arc<FakeStripe>,
    credits: Arc<MemoryCreditRepository>,
    service: BillingService,
    owner: Uuid,
}

async fn send_row(State(stripe): State<Arc<FakeStripe>>, request: Request) -> Response {
    let path = request.uri().path().to_string();
    let body = axum::body::to_bytes(request.into_body(), 10_000).await;
    let form = String::from_utf8(body.unwrap().to_vec()).unwrap();
    stripe.calls.lock().unwrap().push((path.clone(), form));
    if *stripe.is_card_refused.lock().unwrap() {
        return StatusCode::PAYMENT_REQUIRED.into_response();
    }
    if path == "/checkout/sessions" {
        return Json(json!({ "url": "https://pay.test/1" })).into_response();
    }
    Json(stripe.row.lock().unwrap().clone()).into_response()
}

impl StripeWorld {
    async fn build() -> Self {
        let stripe = Arc::new(FakeStripe::default());
        let app = Router::new().fallback(send_row).with_state(stripe.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, app).await });
        let prices = StripePrices {
            starter: "price_s".into(),
            pro: "price_p".into(),
        };
        let provider = StripeProvider::new(StripeConfig {
            url,
            key: "sk_test_1".into(),
            hook_secret: SECRET.into(),
            prices,
            has_tax: false,
        });
        let credits = Arc::new(MemoryCreditRepository::default());
        let service = BillingService {
            provider: Arc::new(provider.unwrap()),
            subscriptions: Arc::new(MemoryBillingRepository::default()),
            credits: credits.clone(),
            prices: build_prices(),
        };
        let owner = Uuid::new_v4();
        Self {
            stripe,
            credits,
            service,
            owner,
        }
    }

    fn save_row(&self, (price, status): (&str, &str), [start, end]: [DateTime<Utc>; 2]) {
        *self.stripe.row.lock().unwrap() = json!({
            "id": "sub_1", "customer": "cus_1", "status": status, "cancel_at_period_end": false,
            "metadata": { "kilat_workspace_id": self.owner },
            "items": { "data": [{ "id": "si_1", "price": { "id": price },
                "current_period_start": start.timestamp(), "current_period_end": end.timestamp() }] },
        });
    }

    async fn send_event(&self, kind: &str, object: Value) -> Result<(), DomainError> {
        let event = json!({ "id": "evt_1", "type": kind, "data": { "object": object } });
        let body = event.to_string();
        let signature = build_signature((&body, Utc::now().timestamp()), SECRET).unwrap();
        self.service.save_event(&body, &signature).await
    }

    async fn send_payment(&self, price: &str, [start, end]: [DateTime<Utc>; 2]) {
        let line = json!({ "amount": 4_900, "pricing": { "price_details": { "price": price } },
            "period": { "start": start.timestamp(), "end": end.timestamp() } });
        let parent = json!({ "subscription_details": { "subscription": "sub_1" } });
        let invoice = json!({ "parent": parent, "lines": { "data": [line] } });
        self.send_event("invoice.paid", invoice).await.unwrap();
    }
}

#[tokio::test]
async fn add_credits_once_paid() {
    let world = StripeWorld::build().await;
    let start = Utc::now().trunc_subsecs(0);
    let month = [start, start + Duration::days(30)];
    world.save_row(("price_s", "active"), month);
    let changed = json!({ "id": "sub_1" });
    let kind = "customer.subscription.created";
    world.send_event(kind, changed.clone()).await.unwrap();
    assert_eq!(world.credits.find_period(world.owner).await.unwrap(), None);
    world.send_payment("price_s", month).await;
    let first = world.credits.find_period(world.owner).await.unwrap();
    let first = first.unwrap();
    assert_eq!((first.plan, first.granted), (PlanKind::Starter, 2_000));
    world.send_payment("price_s", month).await;
    let same = world.credits.find_period(world.owner).await.unwrap();
    assert_eq!(same.unwrap().id, first.id);
    let next = [month[1], month[1] + Duration::days(30)];
    world.save_row(("price_s", "past_due"), next);
    world.send_event(kind, changed).await.unwrap();
    let late = world.credits.find_period(world.owner).await.unwrap();
    let late = late.unwrap();
    assert_eq!(late.id, first.id);
    assert_eq!(late.open_until, Some(month[1] + Duration::days(3)));
    let refusal = world
        .service
        .load_move(world.owner, (PlanKind::Pro, false))
        .await;
    assert!(matches!(refusal, Err(DomainError::InvalidInput(_))));
}

#[tokio::test]
async fn reject_unsigned_events() {
    let world = StripeWorld::build().await;
    let body = r#"{"type":"invoice.paid","data":{"object":{}}}"#;
    for signature in ["", "t=1,v1=00"] {
        let answer = world.service.save_event(body, signature).await;
        assert!(matches!(answer, Err(DomainError::Unauthorized)));
    }
    assert!(world.stripe.calls.lock().unwrap().is_empty());
}

#[tokio::test]
async fn reject_plans_of_others() {
    let world = StripeWorld::build().await;
    let now = Utc::now();
    world.save_row(("price_other", "active"), [now, now]);
    let changed = json!({ "id": "sub_1" });
    let kind = "customer.subscription.updated";
    world.send_event(kind, changed).await.unwrap();
    let open = world.service.load_open(world.owner).await.unwrap();
    assert_eq!(open, None);
}

#[tokio::test]
async fn show_refused_card() {
    let world = StripeWorld::build().await;
    let start = Utc::now().trunc_subsecs(0);
    let month = [start, start + Duration::days(30)];
    world.save_row(("price_s", "active"), month);
    world.send_payment("price_s", month).await;
    *world.stripe.is_card_refused.lock().unwrap() = true;
    let answer = world.service.set_ending(world.owner, true).await;
    let Err(DomainError::QuotaExceeded(line)) = answer else {
        panic!("The bank did not refuse the card.");
    };
    assert!(line.starts_with("Your bank refused the card."));
}
