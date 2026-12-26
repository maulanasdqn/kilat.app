use super::*;
use crate::api::credit_types::PlanKind;

fn build_plans() -> PublicPlans {
    PublicPlans {
        trial_days: 14,
        currency: "usd".to_string(),
        offers: vec![PlanOffer {
            plan: PlanKind::Starter,
            cents: 4900,
            credits: 2000,
            shops: 5,
            channels: 5,
            people: 3,
            brands: 1,
            posts: 27,
        }],
    }
}

#[test]
fn write_offer_lines() {
    let plans = build_plans();
    let [offer] = plans.offers.as_slice() else {
        panic!("The list has no plan.");
    };
    assert_eq!(format_offer_posts(offer), "About 27 posts a month");
    let limits = "Follow 5 competitors, post to 5 channels, and work with 3 people";
    assert_eq!(format_offer_limits(offer), limits);
    assert_eq!(format_trial_line(Some(&plans)), "14 days free. No card.");
    assert_eq!(format_trial_line(None), "You need no card");
}

#[test]
fn list_open_questions() {
    let plans = build_plans();
    assert_eq!(list_questions(Some(&plans), true).len(), 3);
    assert!(list_questions(None, false).is_empty());
    let rows = list_questions(None, true);
    assert!(rows.iter().all(|row| row.title.contains("Instagram")));
    let rows = list_questions(Some(&plans), false);
    assert!(rows.iter().all(|row| !row.answer.contains("phone")));
}
