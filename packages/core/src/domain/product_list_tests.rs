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
fn age_counts_whole_days() {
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
fn launch_filter_skips_old_and_unknown() {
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
fn finds_gifts_by_price_and_title() {
    assert!(is_gift("Mini Serum", Some(0)));
    assert!(is_gift("E-Gift Card", Some(2500)));
    assert!(is_gift("FREE GIFT with your order", None));
    assert!(!is_gift("Gift Box Candle", Some(2500)));
    assert!(!is_gift("Serum", None));
}
