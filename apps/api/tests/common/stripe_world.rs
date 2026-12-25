#![allow(clippy::unwrap_used, dead_code)]

use std::sync::{Arc, Mutex};

use axum::extract::{Request, State};
use axum::http::{Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use kilat_core::adapter::memory::{
    MemoryAccountRepository, MemoryBillingRepository, MemoryCreditRepository,
};
use kilat_core::adapter::stripe::{build_signature, StripeConfig, StripePrices, StripeProvider};
use kilat_core::application::billing_service::BillingService;
use kilat_core::domain::error::DomainError;
use serde_json::{json, Value};
use uuid::Uuid;

use super::credit_world::build_prices;

const SECRET: &str = "whsec_test";

#[derive(Default)]
pub struct FakeStripe {
    pub rows: Mutex<Vec<Value>>,
    pub calls: Mutex<Vec<String>>,
    pub invoice: Mutex<Vec<Value>>,
    pub is_card_refused: Mutex<bool>,
}

pub struct StripeWorld {
    pub stripe: Arc<FakeStripe>,
    pub credits: Arc<MemoryCreditRepository>,
    pub service: BillingService,
    pub owner: Uuid,
}

impl FakeStripe {
    fn list_open(&self) -> Vec<Value> {
        let rows = self.rows.lock().unwrap().clone().into_iter();
        rows.filter(|row| row["status"] != "canceled").collect()
    }

    fn stop(&self, id: &str) {
        for row in self.rows.lock().unwrap().iter_mut() {
            if row["id"] == id {
                row["status"] = json!("canceled");
            }
        }
    }

    fn build_answer(&self, (method, path): (&Method, &str), query: &str) -> Value {
        let id = path.rsplit('/').next().unwrap_or_default();
        match path {
            "/customers" => json!({ "id": "cus_1" }),
            "/subscriptions" => json!({ "data": self.list_open() }),
            "/checkout/sessions" if method == Method::GET => json!({ "data": [{ "id": "cs_1" }] }),
            "/checkout/sessions" => json!({ "url": "https://pay.test/1" }),
            "/invoices" if query.contains("status=open") => {
                json!({ "data": self.invoice.lock().unwrap().clone() })
            }
            "/invoices" => json!({ "data": [{ "id": "in_1" }] }),
            "/customers/cus_1" => {
                json!({ "invoice_settings": { "default_payment_method": "pm_2" } })
            }
            "/invoice_payments" => {
                json!({ "data": [{ "payment": { "payment_intent": "pi_1" } }], "query": query })
            }
            _ if path.starts_with("/subscriptions/") => {
                if method == Method::DELETE {
                    self.stop(id);
                }
                let rows = self.rows.lock().unwrap();
                let found = rows.iter().find(|row| row["id"] == id);
                found.cloned().unwrap_or_default()
            }
            _ => json!({ "id": id }),
        }
    }
}

async fn send_row(State(stripe): State<Arc<FakeStripe>>, request: Request) -> Response {
    let method = request.method().clone();
    let path = request.uri().path().to_string();
    let query = request.uri().query().unwrap_or_default().to_string();
    let body = axum::body::to_bytes(request.into_body(), 10_000).await;
    let form = String::from_utf8(body.unwrap().to_vec()).unwrap();
    let call = format!("{method} {path} {query}{form}");
    stripe.calls.lock().unwrap().push(call);
    if method == Method::POST && *stripe.is_card_refused.lock().unwrap() {
        return StatusCode::PAYMENT_REQUIRED.into_response();
    }
    Json(stripe.build_answer((&method, &path), &query)).into_response()
}

fn build_provider(url: String) -> StripeProvider {
    let prices = StripePrices {
        starter: "price_s".into(),
        pro: "price_p".into(),
    };
    let config = StripeConfig {
        url,
        key: "sk_test_1".into(),
        hook_secret: SECRET.into(),
        prices,
        has_tax: false,
    };
    StripeProvider::new(config).unwrap()
}

impl StripeWorld {
    pub async fn build() -> Self {
        let stripe = Arc::new(FakeStripe::default());
        let app = Router::new().fallback(send_row).with_state(stripe.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, app).await });
        let credits = Arc::new(MemoryCreditRepository::default());
        let service = BillingService {
            provider: Arc::new(build_provider(url)),
            subscriptions: Arc::new(MemoryBillingRepository::default()),
            credits: credits.clone(),
            waits: Arc::new(MemoryAccountRepository::default()),
            prices: build_prices(),
            late_days: 7,
        };
        Self {
            stripe,
            credits,
            service,
            owner: Uuid::new_v4(),
        }
    }

    pub fn save_row(
        &self,
        (id, price, status): (&str, &str, &str),
        [start, end]: [DateTime<Utc>; 2],
    ) {
        let mut rows = self.stripe.rows.lock().unwrap();
        rows.retain(|row| row["id"] != id);
        let created = rows.len();
        rows.insert(
            0,
            json!({
                "id": id, "customer": "cus_1", "status": status, "created": created,
                "cancel_at_period_end": false, "metadata": { "kilat_workspace_id": self.owner },
                "items": { "data": [{ "id": "si_1", "price": { "id": price },
                    "current_period_start": start.timestamp(),
                    "current_period_end": end.timestamp() }] },
            }),
        );
    }

    pub async fn send_event(&self, kind: &str, object: Value) -> Result<(), DomainError> {
        let event = json!({ "id": "evt_1", "type": kind, "data": { "object": object } });
        let body = event.to_string();
        let signature = build_signature((&body, Utc::now().timestamp()), SECRET).unwrap();
        self.service.save_event(&body, &signature).await
    }

    pub async fn send_payment(&self, (id, price): (&str, &str), [start, end]: [DateTime<Utc>; 2]) {
        let line = json!({ "amount": 4_900, "pricing": { "price_details": { "price": price } },
            "period": { "start": start.timestamp(), "end": end.timestamp() } });
        let parent = json!({ "subscription_details": { "subscription": id } });
        let invoice = json!({ "parent": parent, "lines": { "data": [line] } });
        self.send_event("invoice.paid", invoice).await.unwrap();
    }

    pub fn list_calls(&self, start: &str) -> Vec<String> {
        let calls = self.stripe.calls.lock().unwrap().clone().into_iter();
        calls.filter(|call| call.starts_with(start)).collect()
    }
}
