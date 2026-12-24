#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use chrono::{DateTime, Duration, SubsecRound, Utc};
use common::stripe_world::StripeWorld;
use kilat_core::domain::billing::CheckoutRequest;
use kilat_core::domain::credit::{CreditRepository, PlanKind};
use serde_json::json;

const DONE: &str = "https://kilat.test/done";
const CREATED: &str = "customer.subscription.created";

fn build_month() -> [DateTime<Utc>; 2] {
    let start = Utc::now().trunc_subsecs(0);
    [start, start + Duration::days(30)]
}

fn build_request(world: &StripeWorld, plan: PlanKind) -> CheckoutRequest {
    CheckoutRequest {
        workspace_id: world.owner,
        plan,
        email: "ana@example.com".to_string(),
        customer_id: None,
        trial_ends_at: None,
        done_url: DONE.to_string(),
        back_url: "https://kilat.test/plans".to_string(),
    }
}

async fn read_open_id(world: &StripeWorld) -> String {
    let open = world.service.load_open(world.owner).await.unwrap();
    open.unwrap().subscription_id
}

#[tokio::test]
async fn open_plan_before_event() {
    let world = StripeWorld::build().await;
    let request = build_request(&world, PlanKind::Starter);
    let url = world.service.start_checkout(request).await.unwrap();
    assert_eq!(url, "https://pay.test/1");
    let form = world.list_calls("POST /checkout/sessions ");
    assert!(form[0].contains("customer=cus_1"));
    world.service.load_new_plan(world.owner).await.unwrap();
    assert_eq!(world.service.load_open(world.owner).await.unwrap(), None);
    world.save_row(("sub_1", "price_s", "active"), build_month());
    world.service.load_new_plan(world.owner).await.unwrap();
    assert_eq!(read_open_id(&world).await, "sub_1");
    let period = world.credits.find_period(world.owner).await.unwrap();
    assert_eq!(period.unwrap().granted, 2_000);
}

#[tokio::test]
async fn stop_second_payment_page() {
    let world = StripeWorld::build().await;
    let request = build_request(&world, PlanKind::Starter);
    world.service.start_checkout(request).await.unwrap();
    world.save_row(("sub_1", "price_s", "active"), build_month());
    let request = build_request(&world, PlanKind::Pro);
    let url = world.service.start_checkout(request).await.unwrap();
    assert_eq!(url, DONE);
    assert_eq!(read_open_id(&world).await, "sub_1");
    assert_eq!(world.list_calls("POST /checkout/sessions ").len(), 1);
    assert_eq!(world.list_calls("POST /customers").len(), 1);
}

#[tokio::test]
async fn close_old_payment_page() {
    let world = StripeWorld::build().await;
    for _ in 0..2 {
        let request = build_request(&world, PlanKind::Starter);
        world.service.start_checkout(request).await.unwrap();
    }
    let closed = world.list_calls("POST /checkout/sessions/cs_1/expire");
    assert_eq!(closed.len(), 2);
}

#[tokio::test]
async fn stop_and_refund_second() {
    let world = StripeWorld::build().await;
    let month = build_month();
    world.save_row(("sub_1", "price_s", "active"), month);
    world.save_row(("sub_2", "price_p", "active"), month);
    world.send_payment(("sub_2", "price_p"), month).await;
    let period = world.credits.find_period(world.owner).await.unwrap();
    assert_eq!(period, None);
    let refunds = world.list_calls("POST /refunds");
    assert_eq!(
        refunds,
        ["POST /refunds payment_intent=pi_1&reason=duplicate"]
    );
    assert_eq!(world.list_calls("DELETE /subscriptions/sub_2").len(), 1);
    let first = json!({ "id": "sub_1" });
    world.send_event(CREATED, first).await.unwrap();
    world.send_payment(("sub_1", "price_s"), month).await;
    let second = json!({ "id": "sub_2" });
    let kind = "customer.subscription.deleted";
    world.send_event(kind, second).await.unwrap();
    world.send_payment(("sub_2", "price_p"), month).await;
    assert_eq!(read_open_id(&world).await, "sub_1");
    let period = world.credits.find_period(world.owner).await.unwrap();
    assert_eq!(period.unwrap().plan, PlanKind::Starter);
    assert_eq!(world.list_calls("DELETE").len(), 1);
}
