use super::*;

fn build_product(place: Option<i32>, place_move: Option<PlaceMove>) -> Product {
    serde_json::from_value(serde_json::json!({
        "id": "p1", "source": "shopify", "source_url": "https://harbor.example/products/beans",
        "title": "Beans", "currency": "USD", "updated_at": "2026-12-24T08:00:00Z",
    }))
    .map(|product: Product| Product {
        sales_rank: place,
        place_move,
        ..product
    })
    .expect("The test product did not parse.")
}

#[test]
fn format_moves_as_words() {
    let climbed: PlaceMove =
        serde_json::from_str(r#"{ "kind": "climbed", "from": 14, "to": 3 }"#).unwrap();
    assert_eq!(format_move(climbed), "From place 14 to place 3");
    let new = PlaceMove::New { place: 5 };
    assert_eq!(format_move(new), "New, and already in place 5");
}

#[test]
fn find_head_by_product() {
    let climbed = PlaceMove::Climbed { from: 14, to: 3 };
    let find_title =
        |sort: &str, first: Product| find_place_head(sort, &first).map(|head| head.title);
    let moved = build_product(Some(3), Some(climbed));
    assert_eq!(find_title(CLIMBING, moved.clone()), Some(CLIMBING_TITLE));
    assert_eq!(find_title(BEST_PLACE, moved.clone()), Some(PLACE_TITLE));
    assert_eq!(find_title("newest", moved), None);
    let placed = build_product(Some(3), None);
    assert_eq!(find_title(CLIMBING, placed), Some(PLACE_TITLE));
    let plain = build_product(None, None);
    assert_eq!(find_title(CLIMBING, plain), Some("Newest"));
}

#[test]
fn format_places_of_month() {
    let mut recent = RecentPlaces {
        place: 3,
        first_place: 14,
        since: "2026-12-03T08:00:00Z".into(),
    };
    assert_eq!(
        format_recent_places(&recent),
        "Place 3 now. On December 3, 2026 it was in place 14"
    );
    recent.first_place = 3;
    assert_eq!(
        format_recent_places(&recent),
        "Place 3, the same as on December 3, 2026"
    );
}

#[test]
fn find_lists_without_sales() {
    let shopify = build_product(None, None);
    let tokopedia = Product {
        source: "tokopedia".into(),
        sold_count: Some(3),
        ..shopify.clone()
    };
    assert!(is_sales_hidden(std::slice::from_ref(&shopify)));
    assert!(!is_sales_hidden(&[shopify, tokopedia]));
}
