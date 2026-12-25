use super::*;
use crate::domain::post::{PostClaim, PostProduct, PostWords};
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

fn build_key() -> String {
    format!("images/{}", "a".repeat(64))
}

fn build_post(first_line: &str) -> Post {
    Post {
        words: PostWords {
            first_line: first_line.to_string(),
            text: "Ours do.".to_string(),
            ..PostWords::default()
        },
        plan: Some(PostPlan {
            places: vec![PostPlace::Instagram],
            goes_out_at: read_moment("2026-12-25T23:00:00Z"),
            time_zone: "America/New_York".to_string(),
            is_half_day: true,
            ..PostPlan::default()
        }),
        product: PostProduct {
            image_key: Some(build_key()),
            ..PostProduct::default()
        },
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
    for words in [
        "Fresh beans\n\nOurs do.\n\nPost it from my phone:\nhttps://kilat.test/publish/0000",
        "/planned\n\nYou planned this post for today at 6:00 PM, New York time\n",
    ] {
        assert!(mail.text.contains(words), "{words}: {}", mail.text);
    }
    let html = mail.html.unwrap_or_default();
    let picture = format!("/api/v1/media/{}?size=small", build_key());
    assert!(html.contains(&picture), "{html}");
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
    let wanted = "3 posts need you\n\nFresh beans\nPlanned for today at 6:00 PM. Post it on \
                  Instagram\nSee the picture and the words:\nhttps://kilat.test/publish/";
    assert!(mail.text.starts_with(wanted), "{}", mail.text);
    let wanted = "Gift box\nFinished, but it has no time yet\nPlan it:\n\
                  https://kilat.test/create/posts/";
    assert!(mail.text.contains(wanted), "{}", mail.text);
    assert_eq!(letter.build_daily_mail(&[], now), None);
    let many = vec![build_row(PostTask::Plan, "Beans"); 12];
    let mail = letter.build_daily_mail(&many, now);
    let text = mail.expect("There is no email.").text;
    assert!(text.contains("And 2 more posts\n"));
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
        "Planned for tomorrow at 6:00 PM. One sentence needs a check first"
    );
    let late = read_moment("2026-12-26T14:00:00Z");
    assert!(format_task(&row, late).starts_with("The time was yesterday at 6:00 PM. "));
    let mail = build_letter("").build_due_mail(&row.post, late);
    let text = mail.expect("There is no email.").text;
    let wanted = "One sentence needs a check first\n\nCheck one sentence:\n\
                  https://kilat.test/create/posts/";
    assert!(text.contains(wanted), "{text}");
}

#[test]
fn format_long_words() {
    assert_eq!(format_short_words("Ours\ndo."), "Ours do.");
    let short = format_short_words(&"beans ".repeat(60));
    assert!(short.ends_with("beans…") && short.chars().count() < 202);
}
