use super::super::post_mail::tests::{build_letter, build_row, read_moment};
use super::*;
use crate::domain::post_waiting::PostTask;

fn build_mail(count: usize, start: &str) -> Mail {
    let post = build_row(PostTask::Send, "Fresh beans").post;
    let start = read_moment(start);
    let found = vec![(post, start); count];
    let now = read_moment("2026-12-28T14:14:00Z");
    let mail = build_letter("Northbeam").build_still_mail(Uuid::nil(), &found, now);
    mail.expect("There is no email.")
}

#[test]
fn write_all_late_posts() {
    let mail = build_mail(4, "2026-12-29T23:00:00Z");
    assert_eq!(mail.subject, "Northbeam: your 4 posts still wait");
    let wanted = "Your 4 posts still wait\n\nThey are finished. kilat found new days for all of \
                  them, from tomorrow at 6:00 PM\n\nPlan all 4 again:\nhttps://kilat.test/open/\
                  00000000-0000-0000-0000-000000000000?to=/publish/late\n\n";
    assert!(mail.text.starts_with(wanted), "{}", mail.text);
    assert!(mail.text.contains("one time for these posts"));
    let two = build_mail(2, "2026-12-29T23:00:00Z");
    assert!(two.text.contains("Plan both again:"), "{}", two.text);
}

#[test]
fn write_one_late_post() {
    let mail = build_mail(1, "2026-12-30T23:00:00Z");
    assert_eq!(mail.subject, "Northbeam: your post still waits");
    let wanted = "kilat found a new day for it, on Wednesday at 6:00 PM";
    assert!(mail.text.contains(wanted), "{}", mail.text);
    assert!(mail.text.contains("Plan it again:"), "{}", mail.text);
    let letter = build_letter("Northbeam");
    let now = read_moment("2026-12-28T14:14:00Z");
    assert_eq!(letter.build_still_mail(Uuid::nil(), &[], now), None);
}
