use super::*;

#[test]
fn open_results_with_words() {
    let route = build_search_route("  slow travel mug ");
    let Some(Route::FoundAll { list }) = route else {
        panic!("The search does not open all results.");
    };
    assert_eq!(list.search, "slow travel mug");
    assert_eq!(list.extra, "");
}

#[test]
fn open_ads_with_link() {
    let link = "https://www.facebook.com/ads/library/?id=1234567890123456";
    let route = build_search_route(link);
    assert!(matches!(route, Some(Route::Ads { list }) if list.search == link));
}

#[test]
fn stop_empty_search() {
    assert!(build_search_route("   ").is_none());
}

#[test]
fn open_same_page_early() {
    let route = build_search_route("set").unwrap();
    assert!(route.to_string().starts_with(SEARCH_PATH));
}
