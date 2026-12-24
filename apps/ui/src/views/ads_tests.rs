use super::*;

#[test]
fn brand_address_shows_ads_of_any_age() {
    assert_eq!(
        build_brand_route("Harbor & Co").to_string(),
        "/explorer/ads?sort=running&media=all&min_days=0&brand=Harbor%20%26%20Co"
    );
}
