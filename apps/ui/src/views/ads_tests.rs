use super::*;

#[test]
fn ad_filter_joins_sort_and_media() {
    assert_eq!(build_ad_extra("newest", "video"), "sort=newest&media=video");
}
