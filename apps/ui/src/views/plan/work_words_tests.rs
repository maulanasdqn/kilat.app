use super::*;
use crate::api::credit_types::BillingStatus;
use crate::api::credit_types::LateBill;
use crate::views::plan::late_words::format_late_cancel;
use crate::views::plan::late_words::list_late_cancel;

fn build_work(posts: i64, used_posts: i64, saved_ads: i64) -> OwnWork {
    let planned = ["2027-01-20T17:00:00Z", "2027-01-28T17:00:00Z"];
    OwnWork {
        posts,
        used_posts,
        saved_ads,
        planned: planned.map(str::to_string).to_vec(),
        brands: 1,
        planned_brands: planned.map(|time| vec![time.to_string()]).to_vec(),
        image: None,
        news: None,
        has_open_ads: false,
    }
}

fn build_paid(is_in_trial: bool) -> PaidPlan {
    PaidPlan {
        plan: PlanKind::Starter,
        status: BillingStatus::Active,
        is_ending: false,
        is_in_trial,
        next_bill_at: "2027-01-26T12:00:00Z".to_string(),
        next_bill_cents: 4_900,
        next_credits: 2_000,
        currency: "usd".to_string(),
        card_end: None,
    }
}

fn build_plan(credits_left: i64, posts_left: i64) -> PlanView {
    PlanView {
        plan: PlanKind::Starter,
        ends_at: "2027-01-26T12:00:00Z".to_string(),
        is_over: false,
        granted: 2_000,
        used_before: 0,
        credits_left,
        posts_left,
        work: Vec::new(),
        post_credits: 74,
        carousel_credits: 74,
        can_pay: true,
        subscription: None,
    }
}

#[test]
fn show_made_work() {
    let write = |work: &OwnWork| format_made_work(work, 14).unwrap_or_default().join(" | ");
    assert_eq!(
        write(&build_work(6, 4, 12)),
        "You made 6 posts in two weeks | You used 4 of them, and saved 12 ads"
    );
    assert_eq!(
        write(&build_work(1, 0, 0)),
        "You made 1 post in two weeks | It waits for you in Create"
    );
    assert_eq!(
        write(&build_work(0, 0, 3)),
        "You saved 3 ads | They are in Discover, in Saved"
    );
    assert_eq!(format_made_work(&build_work(0, 0, 0), 14), None);
}

#[test]
fn show_kept_work() {
    let line = format_work_left(&build_work(3, 0, 0));
    assert_eq!(
        line,
        "Your 3 posts are still here. You can read them and download them"
    );
    let line = format_work_left(&build_work(1, 0, 0));
    assert_eq!(
        line,
        "Your 1 post is still here. You can read it and download it"
    );
}

#[test]
fn list_rows_before_cancel() {
    let rows = list_cancel_rows(
        &build_plan(148, 2),
        &build_paid(false),
        &build_work(17, 3, 12),
    );
    let names: Vec<&str> = rows.iter().map(|row| row[0].as_str()).collect();
    assert_eq!(
        names,
        [
            "You keep your 17 posts and 12 saved ads",
            "Your 1 planned post can still go out",
            "Your 148 credits end"
        ]
    );
    assert_eq!(rows[2][1], "Until then, they are enough for 2 posts");
    let rows = list_cancel_rows(&build_plan(0, 0), &build_paid(false), &build_work(0, 0, 0));
    assert_eq!(rows.len(), 1);
}

#[test]
fn count_work_of_brands() {
    let work = OwnWork {
        brands: 2,
        ..build_work(3, 0, 0)
    };
    let rows = list_kept_rows(&work, None);
    assert_eq!(rows[0][0], "You keep your 3 posts in 2 brands");
    assert_eq!(
        rows[1][0],
        "Your 2 planned posts in 2 brands can still go out"
    );
    let rows = list_kept_rows(&work, Some("2027-01-26T12:00:00Z"));
    assert_eq!(rows[1][0], "Your 1 planned post can still go out");
}

#[test]
fn show_cancel_title() {
    let [title, line] = format_cancel_title(&build_paid(false), PlanKind::Pro);
    assert_eq!(title, "Cancel Pro?");
    assert_eq!(
        line,
        "You pay nothing more. Pro works until January 26, 2027, because you paid for it"
    );
    let [title, line] = format_cancel_title(&build_paid(true), PlanKind::Trial);
    assert_eq!(title, "Cancel Starter?");
    assert_eq!(
        line,
        "You pay nothing. Your free trial goes on until January 26, 2027"
    );
}

#[test]
fn show_cancel_with_bill() {
    let bill = LateBill {
        plan: PlanKind::Starter,
        cents: 5_390,
        currency: "usd".to_string(),
        card_end: None,
        tried_at: "2027-01-26T12:00:00Z".to_string(),
        next_try_at: None,
        stops_at: "2027-02-02T12:00:00Z".to_string(),
        credits_left: 148,
        new_credits: 2_000,
        url: None,
    };
    let (mut plan, paid) = (build_plan(148, 2), build_paid(false));
    let [title, line] = format_late_cancel(&plan, &paid, Some(&bill));
    assert_eq!(title, "Cancel Starter?");
    assert_eq!(
        line,
        "You do not pay the open bill of $53.90. Starter stops today"
    );
    let rows = list_late_cancel(&plan, &build_work(17, 3, 12));
    assert_eq!(
        rows[1][0],
        "Your 2 planned posts in 2 brands can still go out"
    );
    assert_eq!(rows[2][0], "Your 148 credits end today");
    plan.is_over = true;
    let [_, line] = format_late_cancel(&plan, &paid, None);
    assert_eq!(line, "You pay nothing more. Starter stopped already");
    assert_eq!(list_late_cancel(&plan, &build_work(0, 0, 0)).len(), 1);
}
