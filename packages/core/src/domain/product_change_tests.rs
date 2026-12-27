use chrono::TimeZone;

use super::*;

fn build_snapshot(day: u32, price: Option<i64>, sold_count: Option<i64>) -> ProductSnapshot {
    ProductSnapshot {
        price,
        sold_count,
        sales_rank: None,
        lowest_price: None,
        captured_at: build_day(day),
    }
}

fn build_day(day: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, day, 8, 0, 0).unwrap()
}

fn build_link(path: &str) -> ProductLink {
    ProductLink {
        product_id: Uuid::nil(),
        domain: "harbor.example".into(),
        path: path.into(),
    }
}

#[test]
fn find_old_price_day() {
    let rows = [
        build_snapshot(1, Some(210_000), None),
        build_snapshot(3, Some(210_000), None),
        build_snapshot(5, None, None),
        build_snapshot(9, Some(185_000), None),
    ];
    let expected = OldPrice {
        price: 210_000,
        until: build_day(3),
    };
    assert_eq!(
        find_old_price((Some(185_000), ProductStock::default()), &rows),
        Some(expected)
    );
    assert_eq!(find_old_price((None, ProductStock::default()), &rows), None);
    assert_eq!(
        find_old_price((Some(185_000), ProductStock::default()), &rows[3..]),
        None
    );
}

#[test]
fn build_sales_two_numbers() {
    let now = build_day(24);
    let one = [build_snapshot(20, None, Some(10_000))];
    assert_eq!(find_recent_sales(&one, now), None);
    let same = [one[0].clone(), build_snapshot(23, None, Some(10_000))];
    assert_eq!(find_recent_sales(&same, now), None);
    let more = [one[0].clone(), build_snapshot(23, None, Some(10_600))];
    let expected = RecentSales {
        count: 600,
        since: build_day(20),
    };
    assert_eq!(find_recent_sales(&more, now), Some(expected));
}

#[test]
fn build_sales_recent_numbers() {
    let now = build_day(24) + Duration::days(20);
    let rows = [
        build_snapshot(1, None, Some(9_000)),
        build_snapshot(23, None, Some(10_000)),
    ];
    assert_eq!(find_recent_sales(&rows, now), None);
}

#[test]
fn match_link_same_product() {
    let link = build_link("/products/mug");
    for url in [
        "https://harbor.example/products/mug",
        "https://www.harbor.example/products/mug/?utm_source=ad",
        "https://harbor.example/collections/new/products/Mug#top",
    ] {
        assert!(link.is_match(Some(url)), "{url}");
    }
    for url in [
        "https://harbor.example/products/mug-large",
        "https://harbor.example/",
        "https://other.example/products/mug",
    ] {
        assert!(!link.is_match(Some(url)), "{url}");
    }
    assert!(!link.is_match(None));
}

#[test]
fn reject_front_page_path() {
    assert_eq!(find_product_path("https://harbor.example/"), None);
    assert_eq!(find_product_path("https://harbor.example"), None);
    let market = find_product_path("https://market.example/harbor/beans-1kg?ref=x");
    assert_eq!(market.as_deref(), Some("/harbor/beans-1kg"));
}

#[test]
fn hide_price_of_size() {
    let build = |day, price, lowest| ProductSnapshot {
        lowest_price: lowest,
        ..build_snapshot(day, Some(price), None)
    };
    let stock = ProductStock {
        has_more_prices: true,
        lowest_price: Some(400),
        ..ProductStock::default()
    };
    let now = (Some(2_100), stock);
    assert_eq!(find_old_price(now, &[build(1, 400, Some(400))]), None);
    assert_eq!(find_old_price(now, &[build(1, 1_500, None)]), None);
    let old = find_old_price(now, &[build(1, 2_500, Some(500))]);
    assert_eq!(old.map(|old| old.price), Some(2_500));
}
