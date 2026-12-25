use super::*;

fn build_brand() -> BrandDetails {
    BrandDetails {
        name: "Northbeam Coffee".to_string(),
        website: Some("northbeam.example".to_string()),
        ..BrandDetails::default()
    }
}

#[test]
fn find_second_site() {
    let brand = build_brand();
    assert!(is_new_site(&brand, "https://www.tallyjar.example/pricing"));
    assert!(!is_new_site(&brand, "https://www.Northbeam.example/shop"));
    assert!(!is_new_site(&brand, "northbeam"));
    assert!(!is_new_site(&BrandDetails::default(), "tallyjar.example"));
}

#[test]
fn find_second_name() {
    let brand = build_brand();
    assert!(is_new_name(&brand, "Tally Jar"));
    assert!(!is_new_name(&brand, " northbeam coffee "));
    assert!(!is_new_name(&brand, ""));
    assert!(!is_new_name(&BrandDetails::default(), "Tally Jar"));
}

#[test]
fn show_host_of_address() {
    let host = format_shown_site("https://www.tallyjar.example/pricing");
    assert_eq!(host, "tallyjar.example");
}
