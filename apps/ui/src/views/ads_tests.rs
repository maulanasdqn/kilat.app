use super::*;

#[test]
fn build_extra_joins_filters() {
    assert_eq!(build_ad_extra("newest", "video"), "sort=newest&media=video");
}
