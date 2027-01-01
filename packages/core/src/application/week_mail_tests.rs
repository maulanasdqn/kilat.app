use chrono::DateTime;
use uuid::Uuid;

use super::super::post_mail::tests::build_letter;
use super::*;
use crate::domain::week_change::PriceDrop;

fn build_ad(title: &str, days: i64, image_key: Option<&str>) -> Ad {
    let ad = serde_json::json!({
        "id": Uuid::from_u128(7), "tenant_id": Uuid::nil(), "source": "meta_ads",
        "source_url": "https://ads.example/1", "title": title, "brand": "Harbor Roast",
        "days_running": days, "image_key": image_key, "version_count": 1,
        "created_at": "2026-12-25T14:00:00Z",
    });
    serde_json::from_value(ad).expect("The ad is not valid.")
}

fn build_new(count: usize, image_key: Option<&str>) -> WeekChange {
    WeekChange::NewAds(Box::new(NewAds {
        brand: "Harbor Roast".to_string(),
        count,
        is_closest: true,
        ad: build_ad("Coffee for two, one price", 2, image_key),
    }))
}

fn build_drop() -> WeekChange {
    WeekChange::LowerPrices(PriceDrop {
        shop_id: Uuid::from_u128(8),
        shop_name: "Old Pine".to_string(),
        count: 12,
        since: DateTime::UNIX_EPOCH,
    })
}

fn build_long() -> WeekChange {
    WeekChange::LongAd(Box::new(build_ad(
        "Your coffee is six months old",
        90,
        None,
    )))
}

fn build_mail(changes: &[WeekChange]) -> Mail {
    let letter = build_letter("Northbeam Coffee");
    let mail = letter.build_week_mail(Uuid::from_u128(1), (changes, Vec::new()));
    mail.expect("There is no email.")
}

fn build_open_link(path: &str) -> String {
    let id = Uuid::from_u128(1);
    format!("https://kilat.test/open/{id}?to={path}")
}

#[test]
fn write_three_changes() {
    let key = format!("images/{}", "a".repeat(64));
    let mail = build_mail(&[build_new(4, Some(&key)), build_drop(), build_long()]);
    assert_eq!(
        mail.subject,
        "Northbeam Coffee: Harbor Roast started 4 ads this week"
    );
    let (ad, shop) = (Uuid::from_u128(7), Uuid::from_u128(8));
    for words in [
        "Harbor Roast started 4 ads this week",
        "“Coffee for two, one price” is the closest to what you sell",
        "Make my version",
        &build_open_link(&format!("/create/ad/{ad}")),
        "Old Pine lowered the price of 12 products",
        "See the prices",
        &build_open_link(&format!("/explorer/shops/{shop}/prices/0")),
        "“Your coffee is six months old” from Harbor Roast runs for 90 days now",
        "See why it lasts",
        &build_open_link(&format!("/explorer/ads/{ad}")),
        WEEK_END,
    ] {
        assert!(mail.text.contains(words), "{words}\n{}", mail.text);
    }
    let html = mail.html.unwrap_or_default();
    assert!(html.contains(&format!("{key}?size=wide")), "{html}");
    assert!(mail.stop_link.is_some());
}

#[test]
fn write_mail_without_picture() {
    let mail = build_mail(&[build_new(1, None)]);
    let html = mail.html.clone().unwrap_or_default();
    assert!(!html.contains("<img"), "{html}");
    let wanted = "Harbor Roast started 1 ad this week\n\n“Coffee for two, one price”\n";
    assert!(mail.text.starts_with(wanted), "{}", mail.text);
    assert!(mail.text.contains("Make my version"));
}

#[test]
fn write_other_first_change() {
    let mail = build_mail(&[build_drop()]);
    let subject = "Northbeam Coffee: Old Pine lowered the price of 12 products";
    assert_eq!(mail.subject, subject);
    assert!(!mail.text.contains("Make my version"));
    let mail = build_mail(&[build_long()]);
    let subject = "Northbeam Coffee: Harbor Roast runs one ad for 90 days now";
    assert_eq!(mail.subject, subject);
    assert!(mail.text.contains("Make my version"));
}

#[test]
fn hide_quiet_week() {
    let letter = build_letter("Northbeam Coffee");
    assert_eq!(letter.build_week_mail(Uuid::nil(), (&[], Vec::new())), None);
}
