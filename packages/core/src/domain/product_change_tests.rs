use chrono::TimeZone;

use super::*;

fn build_snapshot(day: u32, price: Option<i64>, sold_count: Option<i64>) -> ProductSnapshot {
    ProductSnapshot {
        price,
        sold_count,
        sales_rank: None,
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
fn old_price_has_its_last_day() {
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
    assert_eq!(find_old_price(Some(185_000), &rows), Some(expected));
    assert_eq!(find_old_price(None, &rows), None);
    assert_eq!(find_old_price(Some(185_000), &rows[3..]), None);
}

#[test]
fn recent_sales_need_two_numbers() {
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
fn recent_sales_skip_old_numbers() {
    let now = build_day(24) + Duration::days(20);
    let rows = [
        build_snapshot(1, None, Some(9_000)),
        build_snapshot(23, None, Some(10_000)),
    ];
    assert_eq!(find_recent_sales(&rows, now), None);
}

#[test]
fn link_finds_the_same_product_only() {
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
fn front_page_is_no_product_path() {
    assert_eq!(clean_path("https://harbor.example/"), None);
    assert_eq!(clean_path("https://harbor.example"), None);
    let market = clean_path("https://market.example/harbor/beans-1kg?ref=x");
    assert_eq!(market.as_deref(), Some("/harbor/beans-1kg"));
}
