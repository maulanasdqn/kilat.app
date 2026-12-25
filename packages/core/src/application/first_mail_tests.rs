use super::super::post_mail::tests::build_letter;
use super::*;

fn build_ad(days: Option<i64>, brand: Option<&str>) -> Ad {
    let ad = serde_json::json!({
        "id": Uuid::from_u128(7), "tenant_id": Uuid::nil(), "source": "meta_ads",
        "source_url": "https://ads.example/1", "title": "Your coffee is six months old",
        "brand": brand, "days_running": days, "version_count": 1,
        "image_key": format!("images/{}", "a".repeat(64)), "created_at": "2026-12-25T14:00:00Z",
    });
    serde_json::from_value(ad).expect("The ad is not valid.")
}

fn build_mail(days: Option<i64>, brand: Option<&str>) -> Mail {
    let letter = build_letter("Northbeam Coffee");
    letter.build_first_mail(Uuid::from_u128(1), &build_ad(days, brand))
}

#[test]
fn write_first_with_ad() {
    let mail = build_mail(Some(94), Some("Harbor Roast"));
    assert_eq!(
        mail.subject,
        "Northbeam Coffee: start from an ad that lasts"
    );
    let start = "This ad has run for 94 days\n\n“Your coffee is six months old” from Harbor \
        Roast. Make your own version, with your product\n\nMake my version:\n";
    assert!(mail.text.starts_with(start), "{}", mail.text);
    let link = format!(
        "https://kilat.test/open/{}?to=/create/ad/{}",
        Uuid::from_u128(1),
        Uuid::from_u128(7)
    );
    assert!(mail.text.contains(&link), "{}", mail.text);
    assert!(mail.text.contains("You get this email one time"));
    assert!(mail.text.contains("Stop this email: "));
    assert_eq!(mail.html.unwrap_or_default().matches("<img").count(), 1);
}

#[test]
fn write_first_new_ad() {
    let mail = build_mail(Some(1), None);
    assert_eq!(mail.subject, "Northbeam Coffee: start from an ad that fits");
    assert!(mail.text.starts_with("This ad has run for 1 day\n"));
    let mail = build_mail(None, None);
    assert!(mail.text.starts_with("This ad fits your brand\n"));
}

#[test]
fn write_start_without_brand() {
    let mail = build_letter("").build_start_mail();
    assert_eq!(mail.subject, "See three ads that fit your brand");
    let link = "Start with my website:\nhttps://kilat.test/welcome\n";
    assert!(mail.text.contains(link), "{}", mail.text);
}
