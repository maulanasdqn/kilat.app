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

fn build_plan(day: u32) -> PostPlan {
    PostPlan {
        goes_out_at: build_day(1, day),
        time_zone: "America/New_York".to_string(),
        is_half_day: true,
        ..PostPlan::default()
    }
}

#[test]
fn write_late_mails() {
    let (plan, bill) = build_late();
    let plans = [build_plan(25), build_plan(31), build_plan(28)];
    let mut letter = LateLetter {
        to: "ana@example.com",
        link: "https://kilat.test/settings/credits/payment",
        zone: chrono_tz::America::New_York,
        brand: "Harbor",
        plans: &plans,
    };
    let now = build_day(1, 27);
    let first = letter.build_mail((&plan, &bill), (LateTurn::First, now));
    assert_eq!(
        first.subject,
        "Harbor: your bank did not accept the payment of $49"
    );
    assert_eq!(
        first.text,
        "Your plan still works until February 1.\n\n\
         We tried the card that ends in 4242 on January 25. \
         This can happen when a card is new or has a limit.\n\n\
         Your 2 planned posts stay in the plan. The next one is tomorrow at 10:00 PM.\n\n\
         We try the card again on January 28. \
         If you called your bank, you can leave it like this.\n\n\
         Use a different card:\n\
         https://kilat.test/settings/credits/payment\n\n\
         The link opens kilat. We never ask for your card number in an email.\n"
    );
    letter.brand = "";
    letter.plans = &[];
    let last = letter.build_mail((&plan, &bill), (LateTurn::Last, now));
    assert_eq!(last.subject, "Your kilat plan stops tomorrow");
    let line = "Your plan stops on February 1. Your posts and your saved ads stay.";
    assert!(last.text.starts_with(line));
    let first = letter.build_mail((&plan, &bill), (LateTurn::First, now));
    assert!(!first.text.contains("planned"));
}

#[test]
fn find_late_turn() {
    let (plan, _) = build_late();
    assert_eq!(plan.find_turn(build_day(1, 26)), Some(LateTurn::First));
    assert_eq!(plan.find_turn(build_day(2, 1)), Some(LateTurn::Last));
    assert_eq!(plan.find_turn(build_day(2, 2)), None);
}
