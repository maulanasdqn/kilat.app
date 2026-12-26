use kilat_sources::collect::{find_ad_link, AdLink};
use serde_json::json;

const GOOGLE: &str = "https://adstransparency.google.com/advertiser/AR12/creative/CR34";

fn find_link(text: &str) -> AdLink {
    find_ad_link(text).expect("The link shows no ad.")
}

#[test]
fn find_ad_in_link() {
    let meta = AdLink::Meta("123".into());
    for text in [
        "https://www.facebook.com/ads/library/?id=123",
        " facebook.com/ads/library?active_status=all&id=123&country=US ",
        "https://m.facebook.com/ads/library/?id=123",
    ] {
        assert_eq!(find_link(text), meta, "{text}");
    }
    let google = find_link(&format!("{GOOGLE}?region=US"));
    assert_eq!(google.get_url(), GOOGLE);
}

#[test]
fn reject_other_links() {
    for text in [
        "",
        "Fresh beans",
        "https://www.facebook.com/ads/library/?q=coffee",
        "https://www.facebook.com/brand?id=123",
        "https://facebook.com.bad.example/ads/library/?id=123",
        "https://www.facebook.com/ads/library/?id=12a",
        "https://adstransparency.google.com/advertiser/AR12",
        "https://bad.example/advertiser/AR12/creative/CR34",
        "https://www.tiktok.com/@brand/video/1",
    ] {
        assert_eq!(find_ad_link(text), None, "{text}");
    }
}

#[test]
fn read_one_meta_ad() {
    let items = json!([
        { "id": "9", "brand": "Other", "body": "Other words" },
        { "id": "123", "brand": "Ember & Oak", "body": "We roast each morning" },
    ]);
    let extracted = json!({ "script": items.to_string() });
    let ad = find_link("facebook.com/ads/library/?id=123").read_ad(&extracted);
    let ad = ad.expect("The ad is not there.");
    assert_eq!(ad.brand.as_deref(), Some("Ember & Oak"));
    let other = find_link("facebook.com/ads/library/?id=7");
    assert!(other.read_ad(&extracted).is_none());
}

#[test]
fn read_one_google_ad() {
    let page = json!({ "id": "CR34", "brand": "Nike, Inc.", "image_url": "https://cdn.example/a.png",
        "started": "1669819767", "last_shown": "1798319772" });
    let link = find_link(GOOGLE);
    let ad = link.read_ad(&json!({ "script": page }));
    let ad = ad.expect("The ad is not there.");
    assert_eq!(ad.title, "Nike, Inc. on Google");
    assert_eq!(
        (ad.body.as_deref(), ad.source.as_str()),
        (None, "google_ads")
    );
    let days = ad.started_at.zip(ad.last_shown_at);
    let days = days.map(|(start, end)| (end - start).num_days());
    assert_eq!(days, Some(1487));
    for lost in [json!(null), json!({ "id": "CR35" })] {
        assert!(link.read_ad(&json!({ "script": lost })).is_none());
    }
    assert_eq!(link.build_request().url, GOOGLE);
}
