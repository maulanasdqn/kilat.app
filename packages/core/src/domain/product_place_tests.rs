use super::*;

fn build_history(now: DateTime<Utc>) -> PlaceHistory {
    PlaceHistory {
        place_before: Some(14),
        placed_count: MIN_PLACED_PRODUCTS,
        seen_at: Some(now - Duration::days(60)),
        launched_at: Some(now - Duration::days(400)),
        shop_since: Some(now - Duration::days(90)),
    }
}

#[test]
fn find_climb_after_days() {
    let now = Utc::now();
    let history = build_history(now);
    let climbed = ProductMove::Climbed { from: 14, to: 3 };
    assert_eq!(history.find_move(Some(3), now), Some(climbed));
    assert_eq!(history.find_move(Some(14), now), None);
    assert_eq!(history.find_move(Some(20), now), None);
    assert_eq!(history.find_move(None, now), None);
    let one_day = PlaceHistory {
        place_before: None,
        ..history
    };
    assert_eq!(one_day.find_move(Some(3), now), None);
}

#[test]
fn hide_small_shops() {
    let now = Utc::now();
    let history = PlaceHistory {
        placed_count: MIN_PLACED_PRODUCTS - 1,
        ..build_history(now)
    };
    assert_eq!(history.find_move(Some(3), now), None);
}

#[test]
fn find_new_product() {
    let now = Utc::now();
    let history = PlaceHistory {
        place_before: None,
        seen_at: None,
        launched_at: Some(now - Duration::days(2)),
        ..build_history(now)
    };
    let found = ProductMove::New { place: 5 };
    assert_eq!(history.find_move(Some(5), now), Some(found));
    assert_eq!(history.find_move(Some(11), now), None);
}

#[test]
fn hide_old_products() {
    let now = Utc::now();
    let base = PlaceHistory {
        place_before: None,
        seen_at: None,
        ..build_history(now)
    };
    assert_eq!(base.find_move(Some(5), now), None);
    let first_read = PlaceHistory {
        launched_at: Some(now - Duration::days(2)),
        shop_since: Some(now),
        ..base
    };
    assert_eq!(first_read.find_move(Some(5), now), None);
}

#[test]
fn get_relative_score() {
    let high = ProductMove::Climbed { from: 14, to: 3 };
    let low = ProductMove::Climbed { from: 240, to: 229 };
    assert!(high.get_score() > low.get_score());
    assert!(low.get_score() > 1.0);
}

#[test]
fn find_month_places() {
    let now = Utc::now();
    let build = |days, sales_rank| ProductSnapshot {
        price: None,
        sold_count: None,
        sales_rank,
        lowest_price: None,
        captured_at: now - Duration::days(days),
    };
    let rows = [
        build(50, Some(2)),
        build(20, None),
        build(19, Some(14)),
        build(1, Some(3)),
    ];
    let expected = RecentPlaces {
        place: 3,
        first_place: 14,
        since: now - Duration::days(19),
    };
    assert_eq!(find_recent_places(&rows, now), Some(expected));
    assert_eq!(find_recent_places(&rows[..2], now), None);
}
