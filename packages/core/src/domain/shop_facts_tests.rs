use super::*;

fn build_span((started, seen): (i64, i64), now: DateTime<Utc>) -> AdSpan {
    AdSpan {
        start_order: now - Duration::days(started),
        last_seen_at: now - Duration::days(seen),
        countries: Vec::new(),
    }
}

#[test]
fn count_live_ads() {
    let now = Utc::now();
    let spans = [(2, 0), (40, 1), (90, 30), (6, 6)].map(|span| build_span(span, now));
    let long = Some(now - Duration::days(60));
    let ads = count_recent_ads(&spans, (long, now));
    assert_eq!((ads.live_count, ads.new_count), (3, 2));
    let short = Some(now - Duration::days(3));
    assert_eq!(count_recent_ads(&spans, (short, now)).new_count, 0);
    assert_eq!(count_recent_ads(&[], (None, now)), RecentAds::default());
}

#[test]
fn write_known_facts() {
    let build = |live_count, new_count, product_count, launch_count| ShopFacts {
        ads: RecentAds {
            live_count,
            new_count,
        },
        product_count,
        launch_count,
    };
    assert_eq!(
        build(14, 6, 0, 0).list_lines(),
        ["They have 14 ads now, and 6 of them are new this week"]
    );
    assert_eq!(
        build(1, 0, 120, 1).list_lines(),
        [
            "They have 1 ad now",
            "They sell 120 products, and 1 of them is new in the last 30 days"
        ]
    );
    assert_eq!(build(0, 0, 0, 3).build_note(), None);
    assert_eq!(
        build(2, 0, 9, 0).build_note().as_deref(),
        Some("What kilat knows: They have 2 ads now. They sell 9 products")
    );
}
