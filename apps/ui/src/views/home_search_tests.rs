use super::*;

#[test]
fn open_discover_with_words() {
    let route = build_search_route("  slow travel mug ");
    let Some(Route::Ads { list }) = route else {
        panic!("The search does not open Discover.");
    };
    assert_eq!(list.search, "slow travel mug");
    assert_eq!(list.extra, "");
}

#[test]
fn stop_empty_search() {
    assert!(build_search_route("   ").is_none());
}
