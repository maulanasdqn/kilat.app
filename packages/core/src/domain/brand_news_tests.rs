use uuid::Uuid;

use super::*;
use crate::domain::marketing::AdDraft;
use crate::domain::source_search::SearchState;

fn build_ad(brand: &str, days: i64, now: DateTime<Utc>) -> Ad {
    let draft = serde_json::json!({
        "source": "meta_ads", "source_url": "https://ads.example/1", "title": brand,
        "brand": brand, "started_at": now - Duration::days(days),
    });
    Ad {
        id: Uuid::new_v4(),
        tenant_id: Uuid::nil(),
        details: serde_json::from_value::<AdDraft>(draft).expect("The draft is not valid."),
        product_types: Vec::new(),
        landing_domain: None,
        days_running: Some(days),
        last_seen_at: None,
        days_since_seen: None,
        shop_id: None,
        image_key: None,
        days_since_found: None,
        version_count: 1,
        live_count: 0,
        is_stopped: false,
        created_at: now,
    }
}

#[test]
fn count_new_ads() {
    let now = Utc::now();
    let taste = BrandTaste {
        own_name: "Northbeam".into(),
        rivals: vec![
            "harbor roast".into(),
            "Mill Lane".into(),
            "Northbeam".into(),
        ],
        ..BrandTaste::default()
    };
    let ads = vec![
        build_ad("Mill Lane", 1, now),
        build_ad("Harbor Roast", 2, now),
        build_ad("HARBOR ROAST ", 7, now),
        build_ad("Harbor Roast", 8, now),
        build_ad("Pine", 1, now),
        build_ad("Northbeam", 1, now),
        build_ad("Mill Lane", -2, now),
    ];
    let news = build_brand_news(ads, &taste, now);
    let rows: Vec<(&str, usize)> = news
        .iter()
        .map(|row| (row.brand.as_str(), row.ad_count))
        .collect();
    assert_eq!(rows, [("Harbor Roast", 2), ("Mill Lane", 1)]);
}

#[test]
fn show_home_ad() {
    let now = Utc::now();
    let taste = BrandTaste {
        countries: vec!["US".into()],
        rivals: vec!["Mill Lane".into()],
        ..BrandTaste::default()
    };
    let build = |codes: &[&str]| {
        let mut ad = build_ad("Mill Lane", 1, now);
        ad.details.countries = codes.iter().map(ToString::to_string).collect();
        ad
    };
    let (far, near) = (build(&["DE"]), build(&["CA", "US"]));
    let news = build_brand_news(vec![far.clone(), near.clone(), build(&["US"])], &taste, now);
    assert_eq!(
        (news[0].ad_count, news[0].ad.as_ref().map(|ad| ad.id)),
        (3, Some(near.id))
    );
    let news = build_brand_news(vec![far.clone(), build(&["FR"])], &taste, now);
    assert_eq!(news[0].ad.as_ref().map(|ad| ad.id), Some(far.id));
}

fn build_search(looked_days: Option<i64>, tried_days: Option<i64>) -> SourceSearch {
    let now = Utc::now();
    let topic = serde_json::json!({
        "source": "meta_ads", "word": "mill lane", "country": "US", "state": "found",
        "priority": 1, "row_count": 0, "started_at": now, "next_try_at": null,
        "looked_at": looked_days.map(|days| now - Duration::days(days)),
        "tried_at": tried_days.map(|days| now - Duration::days(days)),
    });
    serde_json::from_value(topic).expect("The search is not valid.")
}

#[test]
fn show_look_state() {
    let now = Utc::now();
    let state = |searches: &[SourceSearch]| LookTimes::build(searches, now).find_state();
    assert_eq!(state(&[]), NewsState::Waiting);
    assert_eq!(state(&[build_search(None, Some(0))]), NewsState::Waiting);
    assert_eq!(state(&[build_search(Some(1), Some(0))]), NewsState::Quiet);
    let broken = [build_search(Some(4), Some(3)), build_search(Some(0), None)];
    assert_eq!(state(&broken), NewsState::Failed);
    let mut running = build_search(Some(4), Some(3));
    running.state = SearchState::Running;
    assert_eq!(state(&[running.clone()]), NewsState::Looking);
    running.started_at = now - Duration::minutes(11);
    assert_eq!(state(&[running]), NewsState::Failed);
}

#[test]
fn list_product_ads() {
    let now = Utc::now();
    let taste = BrandTaste {
        matcher: crate::domain::product_type::TypeMatcher::build(&["Coffee beans".into()]),
        rivals: vec!["Mill Lane".into()],
        ..BrandTaste::default()
    };
    let build = |brand: &str, days: i64| {
        let mut ad = build_ad(brand, days, now);
        ad.details.body = Some("Fresh coffee beans".into());
        ad.product_types = vec!["Coffee beans".into()];
        ad
    };
    let ads = vec![
        build("Fern", 3),
        build("Pine", 1),
        build("Mill Lane", 1),
        build("Oak", 9),
    ];
    let news = build_product_news(ads, &taste, now);
    let brands: Vec<_> = news
        .iter()
        .filter_map(|row| row.ad.details.brand.as_deref())
        .collect();
    assert_eq!(brands, ["Pine", "Fern"]);
}

#[test]
fn show_live_ad_first() {
    let now = Utc::now();
    let build = |days: i64, seen: Option<i64>| Ad {
        days_since_seen: seen,
        ..build_ad("Fern", days, now)
    };
    let (old, live) = (build(400, Some(44)), build(91, Some(0)));
    assert_eq!(count_live_ads(&[old.clone(), live.clone()]), 1);
    let found = find_proven_ad(vec![old.clone(), live.clone()]);
    assert_eq!(found.map(|ad| ad.id), Some(live.id));
    let found = find_proven_ad(vec![old.clone(), build(3, None)]);
    assert_eq!(found.map(|ad| ad.id), Some(old.id));
    assert!(find_proven_ad(Vec::new()).is_none());
}
