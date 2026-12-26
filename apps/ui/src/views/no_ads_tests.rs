use super::*;

#[test]
fn write_young_ad_count() {
    assert_eq!(
        format_young_ads(1),
        "1 ad runs for a shorter time than your filter allows"
    );
    assert_eq!(
        format_young_ads(4),
        "4 ads run for a shorter time than your filter allows"
    );
}
