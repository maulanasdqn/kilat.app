use super::*;

#[test]
fn build_brand_address_ages() {
    assert_eq!(
        build_brand_route("Harbor & Co").to_string(),
        "/explorer/ads?sort=running&media=all&min_days=0&brand=Harbor%20%2526%20Co"
    );
}

#[test]
fn restore_list_address() {
    for name in ["Moss & Rye", "A+B", "100% Bean", "Café #1", "Q=A?"] {
        let mut route = build_brand_route(name);
        if let Route::Ads { list } = &mut route {
            list.search = name.to_string();
        }
        assert_eq!(route.to_string().parse::<Route>().ok(), Some(route));
    }
}
