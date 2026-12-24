use chrono::TimeZone;
use uuid::Uuid;

use super::*;
use crate::domain::billing::{BillingStatus, Subscription};

fn build_day(month: u32, day: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2027, month, day, 3, 0, 0).unwrap()
}

fn build_late() -> (LatePlan, LateBill) {
    let subscription = Subscription {
        created_at: build_day(1, 1),
        customer_id: "cus_1".to_string(),
        subscription_id: "sub_1".to_string(),
        item_id: "si_1".to_string(),
        plan: PlanKind::Starter,
        status: BillingStatus::PastDue,
        starts_at: build_day(1, 26),
        ends_at: build_day(2, 26),
        is_ending: false,
        trial_ends_at: None,
        workspace_id: None,
        card_end: Some("4242".to_string()),
    };
    let plan = LatePlan {
        workspace_id: Uuid::nil(),
        subscription,
        stops_at: build_day(2, 2),
    };
    let bill = LateBill {
        id: "in_1".to_string(),
        cents: 4_900,
        currency: "usd".to_string(),
        created_at: build_day(1, 26),
        next_try_at: Some(build_day(1, 29)),
        url: None,
    };
    (plan, bill)
}

#[test]
fn write_late_mails() {
    let (plan, bill) = build_late();
    let letter = LateLetter {
        to: "ana@example.com",
        link: "https://kilat.test/settings/credits/payment",
        zone: chrono_tz::America::New_York,
    };
    let first = letter.build_mail((&plan, &bill), LateTurn::First);
    assert_eq!(
        first.text,
        "Your bank did not accept the payment of $49 for Starter.\n\
         We tried the card that ends in 4242.\n\n\
         Your plan and your credits still work until February 1.\n\
         We try again on January 28.\n\n\
         Use a different card, or try this card again:\n\
         https://kilat.test/settings/credits/payment\n"
    );
    let last = letter.build_mail((&plan, &bill), LateTurn::Last);
    assert_eq!(last.subject, "Your kilat plan stops tomorrow");
    let line = "Your plan stops on February 1. Your posts and your saved ads stay.";
    assert!(last.text.contains(line));
}

#[test]
fn find_late_turn() {
    let (plan, _) = build_late();
    assert_eq!(plan.find_turn(build_day(1, 26)), Some(LateTurn::First));
    assert_eq!(plan.find_turn(build_day(2, 1)), Some(LateTurn::Last));
    assert_eq!(plan.find_turn(build_day(2, 2)), None);
}
