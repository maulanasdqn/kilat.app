use super::*;
use crate::api::credit_types::BillingStatus;

fn build_plan(granted: i64, credits_left: i64) -> PlanView {
    PlanView {
        plan: PlanKind::Trial,
        ends_at: "2027-01-07T12:00:00Z".to_string(),
        is_over: false,
        granted,
        used_before: 0,
        credits_left,
        posts_left: credits_left / 74,
        work: Vec::new(),
        post_credits: 74,
        carousel_credits: 74,
        can_pay: false,
        subscription: None,
    }
}

#[test]
fn format_credits_as_posts() {
    let some = "148 credits left, about 2 posts";
    assert_eq!(format_credits_left(148, 2), some);
    let one = "1,074 credits left, about 1 post";
    assert_eq!(format_credits_left(1_074, 1), one);
    assert_eq!(format_credits_left(26, 0), "26 credits left");
    assert_eq!(format_credits_left(1, 0), "1 credit left");
}

#[test]
fn format_each_work() {
    let build = |work, count, credits| WorkCredits {
        work,
        count,
        credits,
    };
    let posts = format_work_line(&build(WorkKind::Post, 17, 1_258));
    assert_eq!(posts, ["17 posts", "1,258 credits"]);
    let look = format_work_line(&build(WorkKind::Look, 2, 24));
    assert_eq!(look, ["2 own questions", "24 credits"]);
    let video = format_work_line(&build(WorkKind::Video, 1, 297));
    assert_eq!(video, ["1 video", "297 credits"]);
}

#[test]
fn count_percent_of_grant() {
    assert_eq!(count_left_percent(&build_plan(2_000, 148)), 7);
    assert_eq!(count_left_percent(&build_plan(0, 0)), 0);
    assert_eq!(count_left_percent(&build_plan(500, 500)), 100);
}

#[test]
fn format_end_of_plan() {
    let open = build_plan(500, 500);
    assert!(format_plan_end(&open).starts_with("It ends on January 7"));
    let over = PlanView {
        is_over: true,
        ..open
    };
    assert!(format_plan_end(&over).starts_with("It ended on January 7"));
}

fn build_paid(plan: PlanKind) -> PlanView {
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
        subscription: Some(paid),
        ..build_plan(2_000, 148)
    }
}

#[test]
fn format_lines_of_plan() {
    let plan = build_paid(PlanKind::Starter);
    assert_eq!(format_plan_title(&plan), "Starter, $49 a month");
    assert!(format_plan_end(&plan).starts_with("Next bill on January 26"));
    let credits = format_new_credits(&plan).unwrap_or_default();
    assert!(credits.starts_with("2,000 new credits come on January 26"));
    let trial = format_plan_end(&build_paid(PlanKind::Trial));
    assert!(trial.starts_with("Your trial is free until January 26"));
    let smaller = build_paid(PlanKind::Pro);
    assert_eq!(format_plan_title(&smaller), "Pro");
    assert!(format_plan_end(&smaller).starts_with("Starter starts on January 26"));
}

#[test]
fn format_cancel_of_plan() {
    let mut plan = build_paid(PlanKind::Starter);
    if let Some(paid) = &mut plan.subscription {
        paid.is_ending = true;
    }
    assert!(format_plan_end(&plan).ends_with("You pay nothing more"));
    assert_eq!(format_new_credits(&plan), None);
}

#[test]
fn show_open_bill() {
    let mut plan = build_paid(PlanKind::Starter);
    if let Some(paid) = &mut plan.subscription {
        paid.status = BillingStatus::PastDue;
    }
    assert_eq!(format_plan_end(&plan), "The last bill is still open");
    let line = "2,000 new credits come after the payment";
    assert_eq!(format_new_credits(&plan).as_deref(), Some(line));
}

#[test]
fn format_start_of_plan() {
    let line = "Starter is your plan now, with 2,000 new credits";
    assert_eq!(format_plan_start(PlanKind::Starter, Some(2_000)), line);
    assert_eq!(
        format_plan_start(PlanKind::Pro, None),
        "Pro is your plan now"
    );
}
