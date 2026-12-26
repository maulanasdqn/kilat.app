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
