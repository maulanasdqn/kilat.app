use super::*;

fn build_ad(body: Option<&str>, image_url: Option<&str>) -> Ad {
    Ad {
        id: "a1".into(),
        source: "google_ads".into(),
        source_url: "https://ads.example/a1".into(),
        title: "Ad".into(),
        brand: None,
        body: body.map(str::to_string),
        landing_url: None,
        video_url: None,
        industry: None,
        image_url: image_url.map(str::to_string),
        image_key: None,
        started_at: None,
        platforms: Vec::new(),
        call_to_action: None,
        landing_domain: None,
        days_running: None,
        shop_id: None,
        created_at: "2026-12-23T00:00:00Z".into(),
    }
}

#[test]
fn ad_image_prefers_the_image_field() {
    let ad = build_ad(None, Some("https://img.example/a.jpg"));
    assert_eq!(
        find_ad_image(&ad).as_deref(),
        Some("https://img.example/a.jpg")
    );
}

#[test]
fn ad_image_reads_the_old_google_body() {
    let ad = build_ad(Some("https://tpc.googlesyndication.com/x.png"), None);
    assert_eq!(
        find_ad_image(&ad).as_deref(),
        Some("https://tpc.googlesyndication.com/x.png")
    );
    assert_eq!(find_ad_text(&ad), "");
}
