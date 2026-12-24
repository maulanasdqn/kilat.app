use chrono::TimeZone;
use uuid::Uuid;

use super::*;
use crate::domain::billing::BillingStatus;
use crate::domain::credit::PlanKind;

fn get_now() -> DateTime<Utc> {
    Utc.timestamp_opt(1_800_000_000, 0).unwrap()
}

fn build_request(hours_left: Option<i64>) -> CheckoutRequest {
    CheckoutRequest {
        workspace_id: Uuid::nil(),
        plan: PlanKind::Starter,
        email: "a@example.com".to_string(),
        customer_id: None,
        trial_ends_at: hours_left.map(|hours| get_now() + Duration::hours(hours)),
        done_url: "https://kilat.test/done".to_string(),
        back_url: "https://kilat.test/back".to_string(),
    }
}

fn find_field(form: &Form, key: &str) -> Option<String> {
    let found = form.iter().find(|(name, _)| name == key);
    found.map(|(_, value)| value.clone())
}

#[test]
fn write_free_days_left() {
    let build = |hours| build_checkout_form(&build_request(hours), ("price_1", false), get_now());
    let long = build(Some(72));
    let end = find_field(&long, "subscription_data[trial_end]");
    assert_eq!(end.as_deref(), Some("1800259200"));
    let short = build(Some(25));
    let days = find_field(&short, "subscription_data[trial_period_days]");
    assert_eq!(days.as_deref(), Some("2"));
    assert_eq!(find_field(&short, "subscription_data[trial_end]"), None);
    for form in [build(None), build(Some(-1))] {
        assert!(form.iter().all(|(key, _)| !key.contains("trial")));
    }
}

#[test]
fn write_owner_of_checkout() {
    let form = build_checkout_form(&build_request(None), ("price_1", true), get_now());
    let owner = "subscription_data[metadata][kilat_workspace_id]";
    assert_eq!(find_field(&form, owner), Some(Uuid::nil().to_string()));
    let email = find_field(&form, "customer_email");
    assert_eq!(email.as_deref(), Some("a@example.com"));
    let tax = find_field(&form, "automatic_tax[enabled]");
    assert_eq!(tax.as_deref(), Some("true"));
    let known = CheckoutRequest {
        customer_id: Some("cus_1".to_string()),
        ..build_request(None)
    };
    let form = build_checkout_form(&known, ("price_1", false), get_now());
    assert_eq!(find_field(&form, "customer").as_deref(), Some("cus_1"));
    assert_eq!(find_field(&form, "customer_email"), None);
}

#[test]
fn stop_trial_in_upgrade() {
    let at = get_now();
    let build = |starts_at| Subscription {
        created_at: starts_at,
        customer_id: "cus_1".to_string(),
        subscription_id: "sub_1".to_string(),
        item_id: "si_1".to_string(),
        plan: PlanKind::Starter,
        status: BillingStatus::Active,
        starts_at,
        ends_at: at + Duration::days(9),
        is_ending: false,
        trial_ends_at: Some(at),
        workspace_id: None,
        card_end: None,
    };
    let trial = build(at - Duration::days(1));
    let form = build_upgrade_form(&trial, ("price_2", at));
    assert_eq!(find_field(&form, "trial_end").as_deref(), Some("now"));
    assert_eq!(find_field(&form, "billing_cycle_anchor"), None);
    let form = build_preview_form(&build(at), ("price_2", at));
    let anchor = "subscription_details[billing_cycle_anchor]";
    assert_eq!(find_field(&form, anchor).as_deref(), Some("now"));
    assert_eq!(find_field(&form, "subscription_details[trial_end]"), None);
}
