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
        last_seen_at: None,
        days_since_seen: None,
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

fn build_seen_ad(source: &str, days_since_seen: i64) -> Ad {
    let mut ad = build_ad(None, None);
    ad.source = source.into();
    ad.last_seen_at = Some("2026-12-20T08:00:00Z".into());
    ad.days_since_seen = Some(days_since_seen);
    ad
}

#[test]
fn ad_is_live_only_after_a_new_check() {
    let today = build_seen_ad("meta_ads", 0);
    let recent = build_seen_ad("meta_ads", 2);
    let old = build_seen_ad("meta_ads", 3);
    assert_eq!(
        find_ad_state(&today).as_deref(),
        Some("We saw it live today")
    );
    assert_eq!(
        find_ad_state(&recent).as_deref(),
        Some("We saw it live on December 20, 2026")
    );
    assert_eq!(
        find_ad_state(&old).as_deref(),
        Some("Last checked on December 20, 2026")
    );
}

#[test]
fn ad_state_does_not_say_live_for_other_sources() {
    let google = build_seen_ad("google_ads", 0);
    assert_eq!(
        find_ad_state(&google).as_deref(),
        Some("Last checked on December 20, 2026")
    );
    assert_eq!(find_ad_state(&build_ad(None, None)), None);
}

#[test]
fn ad_run_names_the_brand_and_the_days() {
    let mut ad = build_seen_ad("meta_ads", 0);
    ad.brand = Some("Harbor Roast".into());
    ad.days_running = Some(94);
    ad.platforms = vec!["FACEBOOK".into(), "audience_network".into()];
    assert_eq!(
        format_ad_run(&ad, &list_ad_places(&ad)),
        "Harbor Roast has run this ad on Facebook and Audience Network for 94 days"
    );
    ad.days_since_seen = Some(9);
    ad.days_running = Some(1);
    assert_eq!(
        format_ad_run(&ad, &[]),
        "Harbor Roast ran this ad for 1 day"
    );
}

#[test]
fn ad_run_says_when_the_start_is_not_known() {
    let ad = build_seen_ad("google_ads", 0);
    assert_eq!(
        format_ad_run(&ad, &[]),
        "An unknown brand ran this ad. The source does not show since when"
    );
}
