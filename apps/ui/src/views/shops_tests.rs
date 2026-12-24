use super::*;

#[test]
fn build_niche_encodes_name() {
    assert_eq!(build_niche_extra("Skin Care"), "niche=Skin%20Care");
}
