use super::*;
use crate::api::brand_types::Country;

fn build_brand(code: &str) -> Brand {
    let mut brand: Brand = serde_json::from_value(serde_json::json!({
        "countries": [], "details": {},
    }))
    .unwrap();
    brand.countries.push(Country {
        code: code.to_string(),
        name: code.to_string(),
    });
    brand
}

fn list_paths(address: &str) -> Vec<String> {
    let route: Route = address.parse().unwrap();
    list_early_paths(&route, (&build_brand("US"), "Asia/Tokyo"))
}

#[test]
fn list_first_ads() {
    let list = "/ads?page=1&per_page=25&sort=running&media=all&min_days=30&country=US";
    assert_eq!(
        list_paths("/explorer/ads"),
        [list, "/brand/ads?limit=6"].map(String::from)
    );
    let words = list_paths("/explorer/ads?q=dark%20roast&page=2");
    let list = "/ads?page=2&per_page=25&q=dark%20roast&sort=running&media=all&min_days=30";
    assert_eq!(words, [format!("{list}&country=US")]);
}

#[test]
fn use_brand_without_market() {
    let paths = list_paths("/explorer/ads?sort=newest&media=all&min_days=0&brand=Harbor");
    let list = "/ads?page=1&per_page=25&sort=newest&media=all&min_days=0&brand=Harbor";
    assert_eq!(paths, [list]);
}

#[test]
fn list_page_answers() {
    assert_eq!(list_paths("/explorer/ads/7"), ["/ads/7"]);
    assert_eq!(list_paths("/explorer/products/7"), ["/products/7"]);
    assert_eq!(list_paths("/"), ["/brand/week"]);
    assert!(list_paths("/settings").is_empty());
}

#[test]
fn list_own_answers() {
    let zone = "time_zone=Asia/Tokyo";
    assert_eq!(list_paths("/publish"), [format!("/plan?week=0&{zone}")]);
    assert_eq!(list_paths("/publish/ideas"), ["/plan/ideas"]);
    let results = format!("/results?days=30&sort=newest&max=20&{zone}");
    assert_eq!(list_paths("/results"), [results]);
}

#[test]
fn reject_odd_tokens() {
    assert!(is_link_token("aB3_-9"));
    for token in ["", "../account", "a/b", "a?b", "a%2Fb"] {
        assert!(!is_link_token(token), "{token}");
    }
}
