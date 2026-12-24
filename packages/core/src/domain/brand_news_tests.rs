use uuid::Uuid;

use super::*;
use crate::domain::marketing::AdDraft;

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
fn show_ad_of_home_country() {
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
    assert_eq!((news[0].ad_count, news[0].ad.id), (3, near.id));
    let news = build_brand_news(vec![far.clone(), build(&["FR"])], &taste, now);
    assert_eq!(news[0].ad.id, far.id);
}
