use super::*;

#[test]
fn search_path_encodes_and_trims() {
    assert_eq!(
        build_search_path("  glow skin "),
        "/search?q=glow%20skin&limit=5"
    );
}
