use chrono::TimeZone;

use super::*;

fn build_day(day: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2027, 1, day, 9, 0, 0).unwrap()
}

fn build_subscription() -> Subscription {
    Subscription {
        created_at: build_day(1),
        customer_id: "cus_1".to_string(),
        subscription_id: "sub_1".to_string(),
        item_id: "si_1".to_string(),
        plan: PlanKind::Starter,
        status: BillingStatus::Active,
        starts_at: build_day(1),
        ends_at: build_day(14),
        is_ending: false,
        trial_ends_at: None,
        workspace_id: None,
        card_end: None,
    }
}

#[test]
fn build_payment_after_trial() {
    let paid = build_subscription();
    assert_eq!(
        paid.build_payment().map(|row| row.ends_at),
        Some(build_day(14))
    );
    let trial_ends_at = Some(build_day(14));
    let trial = Subscription {
        trial_ends_at,
        ..paid.clone()
    };
    assert_eq!(trial.build_payment(), None);
    let after = Subscription {
        starts_at: build_day(14),
        ..trial
    };
    assert!(after.build_payment().is_some());
    let status = BillingStatus::PastDue;
    assert_eq!(Subscription { status, ..paid }.build_payment(), None);
}

#[test]
fn add_days_for_payment() {
    let open = build_subscription();
    let end = build_day(14);
    assert_eq!(open.find_last_moment(end, 7), build_day(21));
    let is_ending = true;
    let ending = Subscription {
        is_ending,
        ..open.clone()
    };
    assert_eq!(ending.find_last_moment(end, 7), end);
    let status = BillingStatus::Ended;
    assert_eq!(
        Subscription { status, ..open }.find_last_moment(end, 7),
        end
    );
}
