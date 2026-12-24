use super::*;

#[test]
fn niche_filter_encodes_the_name() {
    assert_eq!(build_niche_extra("Skin Care"), "niche=Skin%20Care");
}

#[test]
fn new_shops_limit_the_age() {
    assert_eq!(
        build_shop_view("new"),
        "sort=launches&opened_within_days=365"
    );
    assert_eq!(build_shop_view("ads"), "sort=ads");
}
