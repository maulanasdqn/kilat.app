use super::*;
use crate::api::credit_types::BillingStatus;
use crate::api::credit_types::PaidPlan;

fn build_plan(plan: PlanKind, has_plan: bool) -> PlanView {
    let paid = PaidPlan {
        plan: PlanKind::Starter,
        status: BillingStatus::Active,
        is_ending: false,
        is_in_trial: plan == PlanKind::Trial,
        next_bill_at: "2027-01-26T12:00:00Z".to_string(),
        next_bill_cents: 4_900,
        next_credits: 2_000,
        currency: "usd".to_string(),
        card_end: None,
    };
    PlanView {
        plan,
        ends_at: "2027-01-26T12:00:00Z".to_string(),
        is_over: false,
        granted: 500,
        used_before: 0,
        credits_left: 8,
        posts_left: 0,
        work: Vec::new(),
        post_credits: 74,
        can_pay: true,
        subscription: has_plan.then_some(paid),
    }
}

fn build_offers() -> PlanOffers {
    let build = |plan, cents, credits| PlanOffer {
        plan,
        cents,
        credits,
        shops: 5,
        channels: 5,
        people: 3,
        brands: 1,
        posts: 27,
    };
    PlanOffers {
        currency: "usd".to_string(),
        offers: vec![
            build(PlanKind::Starter, 4_900, 2_000),
            build(PlanKind::Pro, 9_900, 5_000),
        ],
        posts_made: 0,
        days: 14,
        advice: None,
        free_until: None,
        current: None,
        is_ending: false,
        is_late: false,
        last_plan: None,
        asked: None,
    }
}

#[test]
fn format_title_of_empty() {
    let mut plan = build_plan(PlanKind::Trial, false);
    assert!(is_empty(&plan));
    let title = "This post needs 74 credits. You have 8";
    assert_eq!(format_empty_title(&plan), title);
    plan.credits_left = 500;
    plan.posts_left = 6;
    assert!(!is_empty(&plan));
    assert_eq!(
        format_empty_title(&plan),
        "You have 500 credits, about 6 posts"
    );
    plan.is_over = true;
    assert_eq!(format_empty_title(&plan), "Your trial ended");
}

#[test]
fn list_choices_in_trial() {
    let offers = build_offers();
    for has_plan in [false, true] {
        let plan = build_plan(PlanKind::Trial, has_plan);
        let open = list_open_offers(&plan, &offers);
        assert_eq!(open.len(), 2);
        let label = format_offer_choice(&plan, &open[0]);
        assert_eq!(label, "Start Starter today, 2,000 new credits");
    }
    let plan = build_plan(PlanKind::Trial, false);
    assert_eq!(format_wait_choice(&plan, 0)[0], "Do this later");
}

#[test]
fn list_choices_in_plan() {
    let offers = build_offers();
    let plan = build_plan(PlanKind::Starter, true);
    let open = list_open_offers(&plan, &offers);
    assert_eq!(open.len(), 1);
    let label = format_offer_choice(&plan, &open[0]);
    assert_eq!(label, "Move to Pro, 5,000 new credits");
    let [wait, detail] = format_wait_choice(&plan, 0);
    assert!(wait.starts_with("Wait until January 26"));
    assert_eq!(detail, "You get 2,000 new credits");
    let last = build_plan(PlanKind::Pro, true);
    assert!(list_open_offers(&last, &offers).is_empty());
}

#[test]
fn format_offer_for_ideas() {
    let mut plan = build_plan(PlanKind::Trial, false);
    assert_eq!(
        format_ideas_title(&plan, 4),
        "You have 8 credits for 4 ideas"
    );
    assert_eq!(format_wait_choice(&plan, 4)[1], "The ideas stay in kilat");
    plan.credits_left = 150;
    plan.posts_left = 2;
    assert!(is_short(&plan, 4) && !is_short(&plan, 2));
    let title = "You have 150 credits, about 2 posts";
    assert_eq!(format_ideas_title(&plan, 4), title);
}
