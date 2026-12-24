use chrono::{Duration, Utc};

use super::*;

fn build_list() -> ListFilter {
    ListFilter {
        source: None,
        search: None,
        page: 1,
        per_page: 10,
    }
}

#[test]
fn build_age_whole_days() {
    let now = Utc::now();
    assert_eq!(
        build_product_age(Some(now - Duration::hours(50)), now),
        Some(2)
    );
    assert_eq!(
        build_product_age(Some(now + Duration::days(1)), now),
        Some(0)
    );
    assert_eq!(build_product_age(None, now), None);
}

#[test]
fn match_recent_launches() {
    let now = Utc::now();
    let filter = ProductFilter {
        launched_after: Some(now - Duration::days(30)),
        ..ProductFilter::build_default(build_list())
    };
    assert!(filter.is_launch_match(Some(now - Duration::days(3))));
    assert!(!filter.is_launch_match(Some(now - Duration::days(90))));
    assert!(!filter.is_launch_match(None));
    assert!(ProductFilter::build_default(build_list()).is_launch_match(None));
}

#[test]
fn find_gifts_by_price() {
    assert!(is_gift("Mini Serum", Some(0)));
    assert!(is_gift("E-Gift Card", Some(2500)));
    assert!(is_gift("FREE GIFT with your order", None));
    assert!(!is_gift("Gift Box Candle", Some(2500)));
    assert!(!is_gift("Serum", None));
}

#[test]
fn select_sort_by_source() {
    let hidden = ["tokopedia".to_string(), "lazada".to_string()];
    let (sold, climbing) = (ProductSort::Sold, ProductSort::Climbing);
    let newest = Some(ProductSort::Newest);
    assert_eq!(ProductSort::select_for(None, None, &hidden), climbing);
    assert_eq!(ProductSort::select_for(Some(sold), None, &hidden), climbing);
    assert_eq!(ProductSort::select_for(None, None, &[]), sold);
    assert_eq!(
        ProductSort::select_for(None, Some("shopify"), &[]),
        climbing
    );
    assert_eq!(
        ProductSort::select_for(None, Some("tokopedia"), &hidden),
        sold
    );
    assert_eq!(
        ProductSort::select_for(newest, None, &hidden),
        ProductSort::Newest
    );
}
