use super::*;

fn build_letter(ready: usize, count: usize) -> BatchLetter {
    BatchLetter {
        to: "a@example.com".into(),
        brand: "Glow".into(),
        link: "https://kilat.test/publish/week".into(),
        follow_link: "https://kilat.test/explorer/brands".into(),
        first_line: (ready > 0).then(|| "When were your beans roasted?".into()),
        picture: None,
        ready,
        count,
        weekly: None,
    }
}

#[test]
fn write_batch_mails() {
    let mail = build_letter(4, 4).build_mail();
    assert_eq!(mail.subject, "Glow: your 4 posts are ready");
    assert!(mail.text.contains("When were your beans roasted?"));
    assert!(mail.text.contains("You read each one before it goes out"));
    assert!(mail.text.contains("https://kilat.test/publish/week"));
    assert!(!mail.text.contains("no credits"));
}

#[test]
fn write_mail_after_failure() {
    let mail = build_letter(3, 4).build_mail();
    assert_eq!(mail.subject, "Glow: 3 of your 4 posts are ready");
    assert!(mail
        .text
        .contains("You used no credits for a post that did not work"));
    let mail = build_letter(0, 4).build_mail();
    assert_eq!(mail.subject, "Glow: kilat could not write your posts");
    assert!(mail.text.contains("Try again"));
    let subject = build_letter(1, 1).build_mail().subject;
    assert_eq!(subject, "Glow: your post is ready");
}

#[test]
fn write_few_posts_reason() {
    let monday = chrono::NaiveDate::from_ymd_opt(2027, 1, 4).expect("The day is wrong.");
    let end = WeeklyEnd {
        monday,
        wanted: 3,
        made: 2,
        reason: Some(FewReason::Credits),
    };
    let letter = BatchLetter {
        weekly: Some(end),
        ..build_letter(2, 2)
    };
    let text = letter.build_mail().text;
    assert!(text.contains("You had credits for 2 this week, not 3"));
    assert!(text.contains("because kilat makes your posts each week"));
    assert!(!text.contains("closed kilat"));
    assert!(!text.contains("Follow a brand"));
    let end = WeeklyEnd {
        reason: Some(FewReason::Ideas),
        ..end
    };
    let letter = BatchLetter {
        weekly: Some(end),
        ..letter
    };
    let text = letter.build_mail().text;
    let line = "Follow a brand:\nhttps://kilat.test/explorer/brands";
    assert!(text.contains(line), "{text}");
}
