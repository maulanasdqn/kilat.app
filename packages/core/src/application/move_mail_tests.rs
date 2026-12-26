use super::*;

fn build_letter() -> MoveLetter<'static> {
    MoveLetter {
        to: "ana@example.com",
        site_url: "https://kilat.app",
        work_link: Some("https://kilat.app/api/v1/move/work/abc"),
        team: None,
        numbers: MoveNumbers {
            drafts: 12,
            planned_posts: 3,
            files: 48,
            credits: 1_240,
            ..MoveNumbers::default()
        },
        own_channels: 0,
        archived_drafts: 0,
        bill: BillLine::Same,
        login: LoginWay::SamePassword,
    }
}

fn build_day() -> MoveMailKind {
    let day = NaiveDate::from_ymd_opt(2027, 1, 18);
    MoveMailKind::Before(day.expect("The day is not valid."))
}

#[test]
fn write_mail_before_move() {
    let mail = build_letter().build_mail(build_day());
    assert_eq!(mail.subject, "Zonehook becomes kilat on Monday, January 18");
    let text = mail.text;
    let rows = "Your 12 drafts, 3 planned posts, 48 photos and clips, and 1,240 credits";
    assert!(text.contains(rows), "{text}");
    assert!(text.contains("You pay the same price, on the same day"));
    assert!(text.contains("new home: kilat.app. We move"));
    assert!(text.contains("move/work/abc"));
    assert!(text.contains("before January 18. A person reads it"));
    assert!(!text.contains("What is different"));
    assert!(!text.contains("archive"));
    let html = mail.html.unwrap_or_default();
    assert!(html.contains("What moves</h2>") && html.contains("Download my work</a>"));
}

#[test]
fn hide_empty_lines() {
    let letter = MoveLetter {
        numbers: MoveNumbers {
            drafts: 1,
            credits: 40,
            ..MoveNumbers::default()
        },
        team: Some("Kopi Senja"),
        own_channels: 1,
        archived_drafts: 2,
        bill: BillLine::Nothing,
        work_link: None,
        login: LoginWay::NewPassword,
        ..build_letter()
    };
    let text = letter.build_mail(build_day()).text;
    assert!(
        text.contains("From Kopi Senja: 1 draft and 40 credits"),
        "{text}"
    );
    assert!(!text.contains("You pay") && !text.contains("Download"));
    assert!(text.contains("What is different\nYou post from your phone."));
    assert!(!text.contains("archive"));
    assert!(text.contains("Tap \"Set a new password\" there first"));
}

#[test]
fn write_archive_line() {
    let letter = MoveLetter {
        archived_drafts: 2,
        ..build_letter()
    };
    let text = letter.build_mail(build_day()).text;
    let line = "The 2 drafts in your archive are only in \"Download my work\"";
    assert!(text.contains(line), "{text}");
}

#[test]
fn write_mail_after_move() {
    let mail = build_letter().build_mail(MoveMailKind::Moved);
    assert_eq!(mail.subject, "Zonehook is kilat now");
    assert!(
        mail.text.contains("https://kilat.app/log-in"),
        "{}",
        mail.text
    );
    assert!(mail.text.contains("What moved\nYour 12 drafts"));
    assert_eq!(format_count(1_234_567), "1,234,567");
}

#[test]
fn write_second_step_mail() {
    let letter = MoveLetter {
        login: LoginWay::SecondStep,
        ..build_letter()
    };
    let text = letter.build_mail(MoveMailKind::Moved).text;
    assert!(text.contains("Your code app does not move with you."));
    assert!(text.contains("turn on the second step to log in again"));
}
