use super::*;

fn build_voice(buyers: &str, tone: &str) -> BrandVoice {
    BrandVoice {
        buyers: buyers.into(),
        tone: tone.into(),
    }
}

#[test]
fn hide_words_without_value() {
    let voice = build_voice("Not shown.", " Friendly and  practical. ").build_clean();
    assert_eq!(voice, build_voice("", "Friendly and practical"));
    let voice = build_voice("Women aged 25 to 34", "See www.bad.example").build_clean();
    assert_eq!(voice, BrandVoice::default());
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
