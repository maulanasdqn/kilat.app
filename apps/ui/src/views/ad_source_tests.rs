use super::*;
use serde_json::json;

fn build_ad(source: &str, brand: Option<&str>) -> Ad {
    let ad = json!({
        "id": "a1", "source": source, "source_url": "link", "title": "Fresh beans",
        "brand": brand, "created_at": "2026-12-26T10:00:00Z",
    });
    serde_json::from_value(ad).expect("The test ad did not parse.")
}

#[test]
fn show_source_with_place() {
    let ad = build_ad("meta_ads", None);
    assert_eq!(
        format_ad_source(&ad, None).as_deref(),
        Some("Found on Meta")
    );
    let line = format_ad_source(&ad, Some("Found in France"));
    assert_eq!(line.as_deref(), Some("Found on Meta in France"));
    let own = build_ad(ADDED_SOURCE, None);
    assert_eq!(format_ad_source(&own, None), None);
}

#[test]
fn show_other_runner_name() {
    let mut ad = build_ad("meta_ads", None);
    assert_eq!(find_other_runner(&ad, "Mill Lane"), None);
    ad.brand = Some("mill lane ".into());
    assert_eq!(find_other_runner(&ad, "Mill Lane"), None);
    ad.brand = Some("Maya Eats".into());
    let line = find_other_runner(&ad, "Mill Lane");
    assert_eq!(line.as_deref(), Some("Run by Maya Eats"));
}
