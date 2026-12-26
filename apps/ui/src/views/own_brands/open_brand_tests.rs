use super::*;
use crate::views::ads::build_rival_route;

#[test]
fn open_known_pages() {
    for path in [
        "/explorer/ads/a1",
        "/create/ad/a1",
        "/publish/late",
        "/settings/account/work",
        "/settings/credits/plans",
        "/publish/weekly",
        "/publish/ideas",
        "/create/posts/p1",
        "/explorer/brand/Mill%20Lane",
        "/explorer/shops/a1/prices/1766928600",
    ] {
        assert_eq!(find_wanted_page(path), path);
    }
}

#[test]
fn open_home_instead() {
    for path in [
        "",
        "https://other.example",
        "//other.example/explorer/ads/a1",
        "/\\other.example",
        "/settings/credits/cancel",
        "/open/a1?to=/create/ad/a1",
        "/unknown",
    ] {
        assert_eq!(find_wanted_page(path), "/", "{path}");
    }
}

#[test]
fn restore_brand_names() {
    for name in ["Moss & Rye", "24/7 Coffee", "100% Bean?", "Café #1", "A+B"] {
        let route = build_rival_route(name);
        assert_eq!(route.to_string().parse::<Route>().ok(), Some(route));
    }
}

#[test]
fn open_credit_page() {
    let path = "/open/a1?to=/settings/credits/empty?post=writing";
    let Ok(Route::OpenBrand { to, .. }) = path.parse::<Route>() else {
        panic!("The address is not known.");
    };
    let page = "/settings/credits/empty?posts=0&post=writing";
    assert_eq!(find_wanted_page(&to), page);
}
