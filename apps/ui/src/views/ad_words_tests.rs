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
        countries: Vec::new(),
        call_to_action: None,
        landing_domain: None,
        days_running: None,
        last_seen_at: None,
        days_since_seen: None,
        shop_id: None,
        days_since_found: None,
        version_count: 1,
        live_count: 0,
        is_stopped: false,
        created_at: "2026-12-23T00:00:00Z".into(),
    }
}

#[test]
fn find_image_prefers_field() {
    let ad = build_ad(None, Some("https://img.example/a.jpg"));
    assert_eq!(
        find_ad_image(&ad).as_deref(),
        Some("https://img.example/a.jpg")
    );
}

#[test]
fn find_image_reads_body() {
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
fn match_live_after_check() {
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
fn format_state_other_sources() {
    let google = build_seen_ad("google_ads", 0);
    assert_eq!(
        find_ad_state(&google).as_deref(),
        Some("Last checked on December 20, 2026")
    );
    assert_eq!(find_ad_state(&build_ad(None, None)), None);
}

#[test]
fn format_run_with_days() {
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
fn format_card_with_days() {
    let mut ad = build_seen_ad("meta_ads", 0);
    ad.brand = Some("Harbor Roast".into());
    ad.days_running = Some(214);
    let lines = [0, 2, 9].map(|days| {
        ad.days_since_seen = Some(days);
        format_card_line(&ad)
    });
    let wanted = [
        "Harbor Roast, live today",
        "Harbor Roast, live on December 20, 2026",
        "Harbor Roast, last checked on December 20, 2026",
    ];
    assert_eq!(lines, wanted.map(|line| (line.to_string(), None)));
    ad.days_running = Some(0);
    let (line, state) = format_card_line(&ad);
    assert_eq!(line, "Harbor Roast started this ad on the day we saw it");
    assert_eq!(state.as_deref(), Some("Last checked on December 20, 2026"));
}

#[test]
fn format_run_found_day() {
    let mut ad = build_seen_ad("google_ads", 0);
    let runs = [Some(41), Some(1), Some(0), None].map(|days| {
        ad.days_since_found = days;
        format_ad_run(&ad, &[])
    });
    assert_eq!(
        runs,
        [
            "We first saw this ad 41 days ago",
            "We first saw this ad 1 day ago",
            "We first saw this ad today",
            "The source does not show when this ad started",
        ]
    );
}

#[test]
fn format_state_google_day() {
    let mut google = build_seen_ad("google_ads", 0);
    google.started_at = Some("2026-11-01T00:00:00Z".into());
    assert_eq!(
        find_ad_state(&google).as_deref(),
        Some("We saw it live today")
    );
}

#[test]
fn format_title_quotes_text() {
    let mut ad = build_ad(None, None);
    ad.title = "Mill Lane on Google".into();
    assert_eq!(format_ad_title(&ad), "Mill Lane on Google");
    ad.source = "meta_ads".into();
    assert_eq!(format_ad_title(&ad), "“Mill Lane on Google”");
}

#[test]
fn count_versions_of_today() {
    let mut ad = build_ad(None, None);
    assert_eq!(find_ad_versions(&ad), None);
    let words = [9, 4, 1, 0].map(|live| {
        ad.version_count = 9;
        ad.live_count = live;
        find_ad_versions(&ad).unwrap_or_default()
    });
    assert_eq!(
        words,
        [
            "9 versions run today",
            "9 versions, 4 run today",
            "9 versions, 1 runs today",
            "9 versions",
        ]
    );
}

#[test]
fn format_table_row() {
    let mut ad = build_seen_ad("meta_ads", 0);
    assert_eq!(format_seen_day(&ad).as_deref(), Some("Live today"));
    ad.days_since_seen = Some(2);
    assert_eq!(
        format_seen_day(&ad).as_deref(),
        Some("Seen December 20, 2026")
    );
    let known = [Country {
        code: "US".into(),
        name: "United States".into(),
    }];
    assert_eq!(format_ad_place(&ad, &known), None);
    ad.countries = vec!["US".into()];
    let place = format_ad_place(&ad, &known);
    assert_eq!(place.as_deref(), Some("United States"));
    ad.countries.push("DE".into());
    let place = format_ad_place(&ad, &known);
    assert_eq!(place.as_deref(), Some("2 countries"));
}

#[test]
fn format_live_version_today() {
    let mut ad = build_seen_ad("google_ads", 0);
    ad.started_at = None;
    ad.version_count = 3;
    ad.live_count = 3;
    assert_eq!(format_seen_day(&ad).as_deref(), Some("Live today"));
}
