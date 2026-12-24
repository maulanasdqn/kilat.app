#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use chrono::{DateTime, Duration, SubsecRound, Utc};
use common::stripe_world::StripeWorld;
use kilat_core::domain::billing::BillingStatus;
use kilat_core::domain::credit::CreditRepository;
use kilat_core::domain::error::DomainError;
use serde_json::json;

const CHANGED: &str = "customer.subscription.updated";

async fn build_late_world() -> (StripeWorld, [DateTime<Utc>; 2]) {
    let world = StripeWorld::build().await;
    let now = Utc::now().trunc_subsecs(0);
    let old = [now - Duration::days(30), now];
    world.save_row(("sub_1", "price_s", "active"), old);
    world.send_payment(("sub_1", "price_s"), old).await;
    let next = [now, now + Duration::days(30)];
    world.save_row(("sub_1", "price_s", "past_due"), next);
    let bill = json!({ "id": "in_2", "amount_remaining": 4_900, "currency": "usd",
        "created": now.timestamp(), "hosted_invoice_url": "https://pay.test/in_2",
        "next_payment_attempt": (now + Duration::days(3)).timestamp() });
    *world.stripe.invoice.lock().unwrap() = vec![bill];
    let changed = json!({ "id": "sub_1" });
    world.send_event(CHANGED, changed).await.unwrap();
    (world, next)
}

#[tokio::test]
async fn load_open_bill() {
    let (world, [now, _]) = build_late_world().await;
    let found = world.service.load_late_bill(world.owner).await.unwrap();
    let (plan, bill) = found.unwrap();
    assert_eq!((bill.id.as_str(), bill.cents), ("in_2", 4_900));
    assert_eq!(bill.next_try_at, Some(now + Duration::days(3)));
    assert_eq!(plan.stops_at, now + Duration::days(7));
    let late = world.service.list_late_plans().await.unwrap();
    assert_eq!(late, [plan]);
}

#[tokio::test]
async fn use_new_card() {
    let (world, next) = build_late_world().await;
    *world.stripe.is_card_refused.lock().unwrap() = true;
    let answer = world.service.pay_late_bill(world.owner).await;
    assert!(matches!(answer, Err(DomainError::QuotaExceeded(_))));
    let open = world.service.load_open(world.owner).await.unwrap();
    assert_eq!(open.unwrap().status, BillingStatus::PastDue);
    *world.stripe.is_card_refused.lock().unwrap() = false;
    world.service.save_new_card(world.owner).await.unwrap();
    let changes = world.list_calls("POST /subscriptions/sub_1");
    assert!(changes[0].contains("default_payment_method=pm_2"));
    let payments = world.list_calls("POST /invoices/in_2/pay");
    assert_eq!(payments.len(), 2);
    world.save_row(("sub_1", "price_s", "active"), next);
    world.stripe.invoice.lock().unwrap().clear();
    world.service.pay_late_bill(world.owner).await.unwrap();
    let period = world.credits.find_period(world.owner).await.unwrap();
    assert_eq!(period.unwrap().starts_at, next[0]);
    let late = world.service.load_late_bill(world.owner).await.unwrap();
    assert_eq!(late, None);
}

#[tokio::test]
async fn stop_plan_with_bill() {
    let (world, _) = build_late_world().await;
    world.service.set_ending(world.owner, true).await.unwrap();
    assert_eq!(world.list_calls("POST /invoices/in_2/void").len(), 1);
    assert_eq!(world.list_calls("DELETE /subscriptions/sub_1").len(), 1);
    assert!(world.list_calls("POST /subscriptions/").is_empty());
    let open = world.service.load_open(world.owner).await.unwrap();
    assert_eq!(open, None);
    let period = world.credits.find_period(world.owner).await.unwrap();
    assert!(period.unwrap().is_over(Utc::now()));
    assert!(world.service.list_late_plans().await.unwrap().is_empty());
}

#[tokio::test]
async fn stop_bill_of_ended_plan() {
    let (world, next) = build_late_world().await;
    world.save_row(("sub_1", "price_s", "canceled"), next);
    world.service.set_ending(world.owner, true).await.unwrap();
    assert!(world.list_calls("DELETE /subscriptions/").is_empty());
    assert_eq!(world.list_calls("POST /invoices/in_2/void").len(), 1);
    let open = world.service.load_open(world.owner).await.unwrap();
    assert_eq!(open, None);
}

#[tokio::test]
async fn reject_old_cancel_page() {
    let (world, next) = build_late_world().await;
    world.save_row(("sub_1", "price_s", "active"), next);
    let answer = world.service.set_ending(world.owner, true).await;
    assert!(matches!(answer, Err(DomainError::AlreadyExists(_))));
    assert!(world.list_calls("DELETE /subscriptions/").is_empty());
    let open = world.service.load_open(world.owner).await.unwrap();
    assert_eq!(open.unwrap().status, BillingStatus::Active);
    let period = world.credits.find_period(world.owner).await.unwrap();
    assert_eq!(period.unwrap().starts_at, next[0]);
}

#[tokio::test]
async fn pay_same_bill_again() {
    let (world, next) = build_late_world().await;
    *world.stripe.is_card_refused.lock().unwrap() = true;
    world.save_row(("sub_1", "price_s", "active"), next);
    world.service.pay_late_bill(world.owner).await.unwrap();
    let open = world.service.load_open(world.owner).await.unwrap();
    assert_eq!(open.unwrap().status, BillingStatus::Active);
}
