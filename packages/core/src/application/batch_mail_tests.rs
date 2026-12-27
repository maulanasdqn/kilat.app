use super::*;

fn find_day() -> Option<DateTime<Tz>> {
    let day: DateTime<chrono::Utc> = "2027-01-26T00:23:00Z".parse().ok()?;
    Some(day.with_timezone(&chrono_tz::America::New_York))
}

fn build_letter(ready: usize, count: usize) -> BatchLetter {
    BatchLetter {
        to: "a@example.com".into(),
        brand: "Glow".into(),
        link: "https://kilat.test/publish/week".into(),
        follow_link: Some("https://kilat.test/explorer/brands".into()),
        first_line: (ready > 0).then(|| "When were your beans roasted?".into()),
        picture: None,
        ready,
        count,
        weekly: None,
        credits: None,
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
    let subject = build_letter(1, 3).build_mail().subject;
    assert_eq!(subject, "Glow: 1 of your 3 posts is ready");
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

fn build_news(count: usize, owner: Option<&str>) -> CreditNews {
    CreditNews {
        count,
        opens_at: find_day(),
        has_open_bill: false,
        owner: owner.map(str::to_string),
        link: Some("https://kilat.test/credits".into()),
    }
}

#[test]
fn write_mail_about_credits() {
    let mut letter = build_letter(2, 3);
    letter.credits = Some(build_news(1, None));
    let mail = letter.build_mail();
    assert_eq!(mail.subject, "Glow: 2 of your 3 posts are ready");
    let line = "1 post waits for credits. New credits come on January 25";
    assert!(mail.text.contains(line), "{}", mail.text);
    assert!(mail.text.contains("Read my posts:"));
    let button = "Get more credits:\nhttps://kilat.test/credits";
    assert!(mail.text.contains(button), "{}", mail.text);
    assert!(!mail.text.contains("You used no credits"));
    letter.credits = Some(build_news(1, Some("sam@example.com")));
    let text = letter.build_mail().text;
    assert!(text.contains("sam@example.com can add credits"));
    assert!(!text.contains("Get more credits"));
}

#[test]
fn write_mail_without_posts() {
    let mut letter = build_letter(0, 3);
    letter.credits = Some(build_news(3, None));
    let mail = letter.build_mail();
    assert_eq!(mail.subject, "Glow: 3 posts wait for credits");
    assert!(mail.text.contains("New credits come on January 25"));
    assert!(mail.text.contains("Get more credits:"));
    assert!(!mail.text.contains("Try again"));
    let news = CreditNews {
        link: None,
        ..build_news(3, None)
    };
    letter.credits = Some(news);
    let text = letter.build_mail().text;
    assert!(text.contains("See my week:"));
    assert!(!text.contains("Get more credits"));
}

#[test]
fn write_mail_about_bill() {
    let mut letter = build_letter(1, 3);
    letter.credits = Some(CreditNews {
        opens_at: None,
        has_open_bill: true,
        ..build_news(2, None)
    });
    let text = letter.build_mail().text;
    let line = "2 posts wait for credits. New credits come after the payment";
    assert!(text.contains(line), "{text}");
    let button = "See the bill:\nhttps://kilat.test/credits";
    assert!(text.contains(button), "{text}");
    assert!(!text.contains("Get more credits"));
}
