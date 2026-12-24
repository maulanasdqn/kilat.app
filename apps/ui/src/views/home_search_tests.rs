use super::*;

#[test]
fn build_search_path_encodes() {
    assert_eq!(
        build_search_path("  glow skin "),
        "/search?q=glow%20skin&limit=5"
    );
}
