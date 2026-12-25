use chrono::TimeZone;
use uuid::Uuid;

use super::*;
use crate::domain::credit::PlanKind;

fn build_text(posts: usize, hours_left: i64) -> Mail {
    let ends_at = Utc.with_ymd_and_hms(2026, 12, 26, 15, 0, 0).unwrap();
    let period = CreditPeriod {
        id: Uuid::new_v4(),
        plan: PlanKind::Trial,
        starts_at: ends_at - Duration::days(14),
        ends_at,
        granted: 230,
        used_before: 0,
        open_until: None,
    };
    let offer = PlanOffer {
        plan: PlanKind::Starter,
        cents: 4_900,
        credits: 2_000,
        shops: 5,
        channels: 5,
        people: 3,
        brands: 1,
    };
    let letter = Letter {
        to: "a@example.com".into(),
        brand: "Northbeam".into(),
        site_url: "https://kilat.test/".into(),
        stop_page: "https://kilat.test/stop".into(),
        stop_call: "https://kilat.test/call".into(),
    };
    let trial = TrialLetter {
        letter: &letter,
        zone: chrono_tz::America::New_York,
        posts,
        offer: &offer,
        currency: "usd",
        post_credits: 74,
    };
    trial.build_mail(&period, ends_at - Duration::hours(hours_left))
}

#[test]
fn write_trial_with_posts() {
    let mail = build_text(6, 72);
    assert_eq!(mail.subject, "Northbeam: your trial ends on Saturday");
    for words in [
        "You made 6 posts with kilat\n",
        "until Saturday, December 26. You gave us no card",
        "Starter costs $49 a month. That is about 27 posts a month. If you start it today, the first bill comes on Saturday",
        "https://kilat.test/settings/credits/plans\n",
        "See my 6 posts:",
        "Stop this email: https://kilat.test/stop",
    ] {
        assert!(mail.text.contains(words), "{words}: {}", mail.text);
    }
}

#[test]
fn write_trial_without_posts() {
    let mail = build_text(0, 30);
    assert!(mail.text.starts_with("Your trial ends on Saturday\n"));
    assert!(mail
        .text
        .contains("Write your first post:\nhttps://kilat.test/create"));
    assert!(!mail.text.contains("first bill"), "{}", mail.text);
    assert!(!mail.text.contains("read and download"));
    let one = build_text(1, 72).text;
    assert!(one.contains("See my 1 post:") && one.contains("download your post"));
}
