use kilat_core::domain::country::find_country;

use super::{build_page_url, build_script, SCROLL_MARK};

#[test]
fn build_scrolling_page_script() {
    let script = build_script(true);
    assert!(!script.contains(SCROLL_MARK));
    assert!(script.contains("const SCROLL_MS = 55000;"));
}

#[test]
fn build_still_search_script() {
    assert!(build_script(false).contains("const SCROLL_MS = 0;"));
}

#[test]
fn build_page_search_url() {
    let country = find_country("AU").expect("AU must be a known country");
    let url = build_page_url("75393241556", country).expect("a page id must make a URL");
    assert!(url.contains("view_all_page_id=75393241556"));
    assert!(url.contains("search_type=page"));
    assert!(url.contains("country=AU"));
    assert!(build_page_url("75393241556x", country).is_err());
}
