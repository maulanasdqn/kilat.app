use super::*;

#[test]
fn build_wider_order() {
    let wider = build_wider_words("left-handed coffee grinder");
    assert_eq!(wider, ["coffee grinder", "left-handed coffee", "grinder"]);
    assert_eq!(build_wider_words("coffee grinder"), ["grinder"]);
    assert!(build_wider_words("grinder").is_empty());
}

#[test]
fn list_parts_of_search() {
    let parts = list_search_parts("decaf  colombia 1");
    assert_eq!(parts, ["decaf colombia", "colombia 1", "decaf", "colombia"]);
    assert!(list_search_parts("beans").is_empty());
}

#[test]
fn hide_common_parts() {
    let parts = list_search_parts("How do grinders work?");
    assert!(parts.contains(&"grinders".to_string()));
    for common in ["How do", "How", "work?"] {
        assert!(!parts.contains(&common.to_string()), "{common}");
    }
    assert!(list_search_parts("warum ist das so").is_empty());
}
