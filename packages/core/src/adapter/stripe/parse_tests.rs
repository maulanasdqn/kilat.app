use serde_json::json;

use super::*;
use crate::domain::credit::PlanKind;

fn build_prices() -> StripePrices {
    StripePrices {
        starter: "price_s".to_string(),
        pro: "price_p".to_string(),
    }
}

fn build_row(price: &str) -> Value {
    json!({
        "id": "sub_1", "created": 1_800_000_000, "customer": "cus_1", "status": "trialing", "trial_end": 1_800_100_000,
        "cancel_at_period_end": false, "metadata": { WORKSPACE_KEY: uuid::Uuid::nil() },
        "default_payment_method": { "card": { "last4": "4242" } },
        "items": { "data": [{ "id": "si_1", "price": { "id": price },
            "current_period_start": 1_800_000_000, "current_period_end": 1_800_100_000 }] },
    })
}

fn build_line(price: &str, amount: i64, end: i64) -> Value {
    json!({ "amount": amount, "period": { "start": 1_800_000_000, "end": end },
        "pricing": { "price_details": { "price": price } } })
}

fn read(kind: &str, object: &Value) -> Option<BillingEvent> {
    let body = json!({ "id": "evt_1", "type": kind, "data": { "object": object } });
    read_event_row(&body.to_string(), &build_prices())
}

#[test]
fn read_subscription_in_trial() {
    let row: SubscriptionRow = serde_json::from_value(build_row("price_p")).unwrap();
    let found = row.build_subscription(&build_prices()).unwrap();
    assert_eq!(found.plan, PlanKind::Pro);
    assert_eq!(found.status, BillingStatus::Active);
    assert_eq!(found.card_end.as_deref(), Some("4242"));
    assert_eq!(found.workspace_id, Some(uuid::Uuid::nil()));
    assert!(found.is_in_trial());
    let other: SubscriptionRow = serde_json::from_value(build_row("price_x")).unwrap();
    assert!(other.build_subscription(&build_prices()).is_none());
}

#[test]
fn read_paid_plan() {
    let parent = json!({ "subscription_details": { "subscription": "sub_1" } });
    let lines = json!([
        build_line("price_s", -2_000, 1_800_050_000),
        build_line("price_p", 9_900, 1_802_600_000)
    ]);
    let invoice = json!({ "parent": parent, "lines": { "data": lines } });
    let Some(BillingEvent::Paid(payment)) = read("invoice.paid", &invoice) else {
        panic!("The payment was not read.");
    };
    assert_eq!(payment.plan, PlanKind::Pro);
    assert_eq!(payment.ends_at.timestamp(), 1_802_600_000);
    let free = json!([build_line("price_s", 0, 1_800_100_000)]);
    let first = json!({ "parent": parent, "lines": { "data": free } });
    assert_eq!(read("invoice.paid", &first), Some(BillingEvent::Other));
}

#[test]
fn read_other_events() {
    let changed = read("customer.subscription.updated", &build_row("price_s"));
    assert_eq!(changed, Some(BillingEvent::Changed("sub_1".to_string())));
    let other = read("customer.created", &json!({ "id": "cus_1" }));
    assert_eq!(other, Some(BillingEvent::Other));
    assert_eq!(read_event_row("no json", &build_prices()), None);
}
