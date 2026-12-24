use super::*;

#[test]
fn build_wider_order() {
    let wider = build_wider_words("left-handed coffee grinder");
    assert_eq!(wider, ["coffee grinder", "left-handed coffee", "grinder"]);
    assert_eq!(build_wider_words("coffee grinder"), ["grinder"]);
    assert!(build_wider_words("grinder").is_empty());
}
