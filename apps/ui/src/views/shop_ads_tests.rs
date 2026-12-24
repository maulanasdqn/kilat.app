use super::*;

#[test]
fn build_path_encodes_name() {
    let path = build_first_ad_path("Bath & Body");
    assert_eq!(path, "/ads?brand=Bath%20%26%20Body&sort=running&per_page=1");
}

#[test]
fn format_detail_names_countries() {
    assert_eq!(format_ads_detail(0), "kilat found no ad of this shop yet");
    assert_eq!(format_ads_detail(1), "1 ad in all countries");
    assert_eq!(
        format_ads_detail(7),
        "7 ads in all countries. The longest first"
    );
}
