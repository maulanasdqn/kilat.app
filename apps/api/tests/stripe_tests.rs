#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use chrono::{Duration, SubsecRound, Utc};
use common::stripe_world::StripeWorld;
use kilat_core::domain::credit::{CreditRepository, PlanKind};
use kilat_core::domain::error::DomainError;
use serde_json::json;

#[tokio::test]
async fn add_credits_once_paid() {
    let world = StripeWorld::build().await;
    let start = Utc::now().trunc_subsecs(0);
    let month = [start, start + Duration::days(30)];
    world.save_row(("sub_1", "price_s", "active"), month);
    let changed = json!({ "id": "sub_1" });
    let kind = "customer.subscription.created";
    world.send_event(kind, changed.clone()).await.unwrap();
    assert_eq!(world.credits.find_period(world.owner).await.unwrap(), None);
    world.send_payment(("sub_1", "price_s"), month).await;
    let first = world.credits.find_period(world.owner).await.unwrap();
    let first = first.unwrap();
    assert_eq!((first.plan, first.granted), (PlanKind::Starter, 2_000));
    world.send_payment(("sub_1", "price_s"), month).await;
    let same = world.credits.find_period(world.owner).await.unwrap();
    assert_eq!(same.unwrap().id, first.id);
    let next = [month[1], month[1] + Duration::days(30)];
    world.save_row(("sub_1", "price_s", "past_due"), next);
    world.send_event(kind, changed).await.unwrap();
    let late = world.credits.find_period(world.owner).await.unwrap();
    let late = late.unwrap();
    assert_eq!(late.id, first.id);
    assert_eq!(late.open_until, Some(month[1] + Duration::days(7)));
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
    world.save_row(("sub_1", "price_other", "active"), [now, now]);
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
    world.save_row(("sub_1", "price_s", "active"), month);
    world.send_payment(("sub_1", "price_s"), month).await;
    *world.stripe.is_card_refused.lock().unwrap() = true;
    let answer = world.service.set_ending(world.owner, true).await;
    let Err(DomainError::QuotaExceeded(line)) = answer else {
        panic!("The bank did not refuse the card.");
    };
    assert!(line.starts_with("Your bank refused the card."));
}
