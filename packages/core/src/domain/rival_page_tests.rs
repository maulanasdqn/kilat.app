use uuid::Uuid;

use super::*;

fn build_ad(title: &str, days: i64, now: DateTime<Utc>) -> Ad {
    let ad = serde_json::json!({
        "id": Uuid::new_v4(), "tenant_id": Uuid::nil(), "source": "meta_ads",
        "source_url": "https://ads.example/1", "title": title, "brand": "Harbor Roast",
        "started_at": now - chrono::Duration::days(days), "days_running": days,
        "days_since_seen": 0, "created_at": now,
    });
    serde_json::from_value(ad).expect("The ad is not valid.")
}

fn build_rows(now: DateTime<Utc>) -> Vec<Ad> {
    [
        ("Gifts from Harbor for dad", 1),
        ("Gifts that smell of coffee", 2),
        ("The coffee gift box", 3),
        ("Fresh coffee on Monday", 4),
        ("Your coffee is six months old", 94),
        ("Coffee for two, $24", 71),
        ("Is your coffee old?", 60),
        ("Harbor coffee is here", 20),
    ]
    .map(|(title, days)| build_ad(title, days, now))
    .to_vec()
}

#[test]
fn build_parts_of_rival() {
    let now = Utc::now();
    let page = build_rival_ads(&build_rows(now), &BrandTaste::default(), now);
    assert_eq!((page.live_count, page.new.count), (8, 4));
    assert_eq!(page.new.ads.len(), 3);
    let word = page.new.word.expect("The ads share no word.");
    assert_eq!((word.word.as_str(), word.count), ("gift", 3));
    let days: Vec<_> = page.long.ads.iter().map(|ad| ad.days_running).collect();
    assert_eq!((page.long.count, days), (2, vec![Some(94), Some(71)]));
    let rows = page.openings.iter();
    let rows: Vec<_> = rows
        .map(|row| (row.opening, row.count, row.ads.len()))
        .collect();
    assert_eq!(rows, [(AdOpening::Offer, 4, 3)]);
}

#[test]
fn hide_ads_that_stopped() {
    let now = Utc::now();
    let mut ads = build_rows(now);
    for ad in &mut ads {
        ad.is_stopped = true;
    }
    let page = build_rival_ads(&ads, &BrandTaste::default(), now);
    assert_eq!((page.live_count, page.long.count), (0, 0));
    assert!(page.openings.is_empty());
}

#[test]
fn hide_early_word() {
    let now = Utc::now();
    let ads: Vec<Ad> = build_rows(now).into_iter().take(6).collect();
    let page = build_rival_ads(&ads, &BrandTaste::default(), now);
    assert_eq!(page.new.word, None);
}
