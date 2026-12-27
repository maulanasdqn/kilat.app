use super::super::post_mail::tests::{build_letter, build_row};
use super::*;
use crate::domain::post_waiting::PostTask;

fn build_mail(role: MemberRole, reason: FewReason, count: usize) -> Mail {
    let post = build_row(PostTask::Send, "Fresh beans").post;
    let waiting = vec![post; count];
    build_letter("Northbeam").build_empty_mail(&EmptyWeek {
        workspace_id: Uuid::nil(),
        role,
        reason,
        can_add: true,
        can_follow: reason != FewReason::Ideas || count == 0,
        has_open_bill: false,
        opens_at: None,
        waiting: &waiting,
    })
}

#[test]
fn write_waiting_posts() {
    let mail = build_mail(MemberRole::Owner, FewReason::Waiting, 3);
    assert_eq!(mail.subject, "Northbeam: your 3 posts still wait for you");
    assert!(mail.text.starts_with("Your 3 posts still wait for you\n"));
    assert!(mail.text.contains("Read the first one:"), "{}", mail.text);
}

#[test]
fn write_way_to_pay() {
    let mail = build_mail(MemberRole::Owner, FewReason::PlanOver, 0);
    assert_eq!(mail.subject, "Northbeam: kilat made no posts this week");
    assert!(mail.text.contains("Choose a plan:"), "{}", mail.text);
    let mail = build_mail(MemberRole::Editor, FewReason::Credits, 0);
    assert!(mail.text.contains("Ask the owner:"), "{}", mail.text);
    assert!(mail.text.contains("?to=/publish/weekly"));
}

#[test]
fn write_way_to_ideas() {
    let mail = build_mail(MemberRole::Owner, FewReason::Ideas, 0);
    assert!(mail.text.contains("Follow a brand:"), "{}", mail.text);
    assert!(mail.text.contains("?to=/explorer/brands"));
    assert!(mail.text.contains("Add my own idea:"), "{}", mail.text);
    assert!(mail.text.contains("?to=/publish/ideas"));
}

#[test]
fn write_way_without_follow() {
    let mail = build_mail(MemberRole::Editor, FewReason::Ideas, 1);
    assert!(mail.text.contains("Add my own idea:"), "{}", mail.text);
    assert!(!mail.text.contains("Follow"), "{}", mail.text);
}

#[test]
fn write_way_to_picture() {
    let mail = build_mail(MemberRole::Editor, FewReason::Picture, 0);
    assert_eq!(mail.subject, "Northbeam: your posts wait for a picture");
    assert!(mail.text.contains("Add a picture:"), "{}", mail.text);
    assert!(mail.text.contains("?to=/publish/ideas"));
    assert!(!mail.text.contains("Follow"), "{}", mail.text);
}

#[test]
fn write_day_of_credits() {
    let day: DateTime<chrono::Utc> = "2027-01-26T00:23:00Z".parse().expect("The day is wrong.");
    let mail = build_letter("Northbeam").build_empty_mail(&EmptyWeek {
        workspace_id: Uuid::nil(),
        role: MemberRole::Owner,
        reason: FewReason::Credits,
        can_add: false,
        can_follow: true,
        has_open_bill: false,
        opens_at: Some(day.with_timezone(&chrono_tz::America::New_York)),
        waiting: &[],
    });
    let line = "Your credits are too low for one post. New credits come on January 25";
    assert!(mail.text.contains(line), "{}", mail.text);
    assert!(mail.text.contains("See my weekly posts:"));
    assert!(!mail.text.contains("Get more credits"));
}

#[test]
fn write_way_to_bill() {
    let build = |role, reason| {
        build_letter("Northbeam").build_empty_mail(&EmptyWeek {
            workspace_id: Uuid::nil(),
            role,
            reason,
            can_add: true,
            can_follow: true,
            has_open_bill: true,
            opens_at: None,
            waiting: &[],
        })
    };
    let text = build(MemberRole::Owner, FewReason::Credits).text;
    assert!(text.contains("See the bill:"), "{text}");
    assert!(text.contains("?to=/settings/credits/payment"));
    assert!(text.contains("New credits come after the payment"));
    let text = build(MemberRole::Owner, FewReason::PlanOver).text;
    assert!(text.contains("Your plan stopped, because the payment did not work"));
    let text = build(MemberRole::Editor, FewReason::Credits).text;
    assert!(text.contains("Ask the owner:"), "{text}");
    let text = build(MemberRole::Owner, FewReason::Ideas).text;
    assert!(!text.contains("See the bill"));
}
