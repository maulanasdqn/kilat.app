use super::*;

#[test]
fn build_search_path_encodes() {
    assert_eq!(
        build_search_path("  glow skin "),
        "/search?q=glow%20skin&limit=5"
    );
}

#[test]
fn show_country_of_brand_count() {
    let country = Country {
        code: "US".to_string(),
        name: "United States".to_string(),
    };
    assert_eq!(
        format_brand_count(2, &[country]),
        "2 ads in the United States"
    );
    assert_eq!(format_brand_count(7, &[]), "7 ads");
}
