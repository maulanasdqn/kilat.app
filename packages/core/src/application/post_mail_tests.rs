use super::*;
use crate::domain::post::{PostClaim, PostWords};
use crate::domain::post_plan::{PostPlace, PostPlan};

fn read_moment(text: &str) -> DateTime<Utc> {
    text.parse().expect("The moment is not valid.")
}

fn build_letter(brand: &str) -> Letter {
    Letter {
        to: "sam@example.com".to_string(),
        brand: brand.to_string(),
        site_url: "https://kilat.test".to_string(),
        stop_page: "https://kilat.test/stop-emails?kind=daily&code=k1".to_string(),
        stop_call: "https://kilat.test/api/v1/mails/stop?kind=daily&key=k1".to_string(),
    }
}

fn build_post(first_line: &str) -> Post {
    Post {
        words: PostWords {
            first_line: first_line.to_string(),
            ..PostWords::default()
        },
        plan: Some(PostPlan {
            places: vec![PostPlace::Instagram],
            goes_out_at: read_moment("2026-12-25T23:00:00Z"),
            time_zone: "America/New_York".to_string(),
            is_half_day: true,
            ..PostPlan::default()
        }),
        ..Post::build_test()
    }
}

fn build_row(task: PostTask, first_line: &str) -> WaitingPost {
    let post = build_post(first_line);
    WaitingPost { task, post }
}

#[test]
fn build_mail_for_time() {
    let now = read_moment("2026-12-25T23:00:00Z");
    let post = build_post("Fresh beans.");
    let mail = build_letter("Northbeam").build_due_mail(&post, now);
    let mail = mail.expect("There is no email.");
    assert_eq!(
        mail.subject,
        "Northbeam: time to post “Fresh beans” on Instagram"
    );
    assert!(mail.text.contains("It is 6:00 PM in New York."));
    assert!(mail.text.contains("https://kilat.test/publish/0000"));
    assert!(mail
        .text
        .contains("Stop this email: https://kilat.test/stop"));
    let link = mail.stop_link.unwrap_or_default();
    assert!(link.contains("/api/v1/mails/stop"));
}

#[test]
fn format_each_post() {
    let now = read_moment("2026-12-25T14:00:00Z");
    let rows = [
        build_row(PostTask::Today, "Fresh beans"),
        build_row(PostTask::Plan, "Gift\nbox"),
        build_row(PostTask::Write, ""),
    ];
    let letter = build_letter("");
    let mail = letter.build_daily_mail(&rows, now);
    let mail = mail.expect("There is no email.");
    assert_eq!(mail.subject, "“Fresh beans” and 2 more posts need you");
    let wanted =
        "“Fresh beans”\nPost it on Instagram today at 6:00 PM.\nhttps://kilat.test/publish/";
    assert!(mail.text.starts_with(wanted), "{}", mail.text);
    let wanted =
        "“Gift box”\nIt is ready. Choose when it goes out.\nhttps://kilat.test/create/posts/";
    assert!(mail.text.contains(wanted), "{}", mail.text);
    assert_eq!(letter.build_daily_mail(&[], now), None);
    let many = vec![build_row(PostTask::Plan, "Beans"); 12];
    let mail = letter.build_daily_mail(&many, now);
    let text = mail.expect("There is no email.").text;
    assert!(text.contains("And 2 more posts."));
}

#[test]
fn format_sentence_problem() {
    let mut row = build_row(PostTask::Check, "Fresh beans");
    row.post.claims = vec![PostClaim {
        sentence: "Ours do.".to_string(),
        true_sentence: None,
        is_own: false,
        needs_link: false,
        price: None,
    }];
    let early = read_moment("2026-12-24T14:00:00Z");
    let line = format_task(&row, early);
    assert_eq!(
        line,
        "One sentence needs you. The plan is tomorrow at 6:00 PM."
    );
    let late = read_moment("2026-12-26T14:00:00Z");
    assert!(format_task(&row, late).ends_with("before you can post it."));
}
