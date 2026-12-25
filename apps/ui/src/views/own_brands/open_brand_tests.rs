use super::*;

#[test]
fn open_known_pages() {
    for path in [
        "/explorer/ads/a1",
        "/create/ad/a1",
        "/publish/late",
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
