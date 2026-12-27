use super::*;

fn build_voice(buyers: &str, tone: &str) -> BrandVoice {
    BrandVoice {
        buyers: buyers.into(),
        tone: tone.into(),
        ..BrandVoice::default()
    }
}

#[test]
fn hide_words_without_value() {
    let voice = build_voice("Not shown.", " Friendly and  practical. ").build_clean("");
    assert_eq!(voice, build_voice("", "Friendly and practical"));
    let voice = build_voice("Women aged 25 to 34", "See www.bad.example").build_clean("");
    assert_eq!(voice, BrandVoice::default());
}

#[test]
fn use_words_for_service() {
    let words = [
        "budget app",
        "",
        "an app that keeps your money safe",
        "receipts",
    ];
    let voice = BrandVoice {
        search_words: words.map(str::to_string).to_vec(),
        ..BrandVoice::default()
    };
    let voice = voice.build_clean("");
    let details = voice.build_details(BrandDetails::default());
    assert_eq!(details.product_types, ["Budget app", "Receipts"]);
    let known = BrandDetails {
        product_types: vec!["Coffee beans".into()],
        ..BrandDetails::default()
    };
    let details = voice.build_details(known);
    assert_eq!(details.product_types, ["Coffee beans"]);
}

#[test]
fn hide_price_without_proof() {
    let site = "All of it for $4.99 a month. Loved by 500 people.";
    let read = |price: &str| {
        let voice = BrandVoice {
            price: price.into(),
            ..BrandVoice::default()
        };
        voice.build_clean(site).price
    };
    assert_eq!(read("$4.99 a month"), "$4.99 a month");
    assert_eq!(read("$4.99/month"), "$4.99/month");
    assert_eq!(read("$5 a month"), "");
    assert_eq!(read("$4 a month"), "");
    assert_eq!(read("Free"), "");
}

#[test]
fn build_facts_from_site() {
    let site = "All of it for $4.99 a month. It reads receipts in five seconds.";
    let voice = BrandVoice {
        price: "$4.99 a month".into(),
        way_to_buy: "Get the app.".into(),
        facts: vec![
            "It reads receipts in five seconds".into(),
            "Half the price of all others".into(),
        ],
        ..BrandVoice::default()
    };
    let facts = voice.build_clean(site).build_facts();
    assert_eq!(facts.way_to_buy, "Get the app");
    assert_eq!(facts.price, "$4.99 a month");
    assert_eq!(facts.others, ["It reads receipts in five seconds"]);
}

#[test]
fn build_text_without_email() {
    let site = SiteProfile {
        name: Some("Northbeam".into()),
        texts: vec![
            "Write to maya@northbeam.example today".into(),
            "x ".repeat(40_000),
        ],
        ..SiteProfile::default()
    };
    let text = site.build_public_text();
    assert!(text.starts_with("Northbeam \n Write to today"));
    assert_eq!(text.chars().count(), MAX_SITE_LETTERS);
}
