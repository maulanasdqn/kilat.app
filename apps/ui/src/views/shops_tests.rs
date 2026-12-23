use super::*;

#[test]
fn niche_filter_encodes_the_name() {
    assert_eq!(build_niche_extra("Skin Care"), "niche=Skin%20Care");
}
