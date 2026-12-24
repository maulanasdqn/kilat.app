use super::*;

#[test]
fn build_brand_address_ages() {
    assert_eq!(
        build_brand_route("Harbor & Co").to_string(),
        "/explorer/ads?sort=running&media=all&min_days=0&brand=Harbor%20%26%20Co"
    );
}
