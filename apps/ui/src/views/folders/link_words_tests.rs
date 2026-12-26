use serde_json::json;

use super::*;

fn build_ad(source: &str, days: Option<i64>, days_since_seen: i64) -> Ad {
    let ad = json!({
        "id": "a1", "source": source, "source_url": "link", "title": "Fresh beans",
        "brand": "Ember & Oak", "days_running": days, "days_since_seen": days_since_seen,
        "last_seen_at": "2026-12-26T10:00:00Z", "created_at": "2026-12-26T10:00:00Z",
    });
    serde_json::from_value(ad).expect("The test ad did not parse.")
}

#[test]
fn find_ad_links() {
    for text in [
        "https://www.facebook.com/ads/library/?id=1234567890123456&country=US",
        " facebook.com/ads/library/?id=123456789012345",
        "https://adstransparency.google.com/advertiser/AR01234567890123/creative/CR01234567890123456789",
        "https://harborroast.example/ad/482",
        "www.tiktok.com/@brand",
    ] {
        assert!(is_ad_link(text), "{text}");
    }
    for text in [
        "",
        "coffee beans",
        "harborroast.example",
        "https://harborroast.example/",
        "https://harborroast.example",
        "salt / pepper",
        "https://",
        "https://www.facebook.com/a",
        "https://www.facebook.com/ads/library/",
        "https://www.facebook.com/ads/library/?id=12345678901234",
        "adstransparency.google.com/advertiser/AR01234567890123456789/creative/CR01",
    ] {
        assert!(!is_ad_link(text), "{text}");
    }
}

#[test]
fn format_run_of_link() {
    let run = |source, days, seen| format_found_run(&build_ad(source, days, seen));
    assert_eq!(run("meta_ads", Some(94), 0), "Runs for 94 days on Meta");
    assert_eq!(run("google_ads", Some(1), 9), "Ran for 1 day on Google");
    assert_eq!(run("meta_ads", Some(0), 0), "Started today on Meta");
    assert_eq!(run("added", None, 0), "You added this on December 26, 2026");
}
