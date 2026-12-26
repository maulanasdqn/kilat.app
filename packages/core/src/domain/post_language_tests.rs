use super::*;
use crate::domain::brand_profile::BrandDetails;

fn find(countries: &[&str], language: Option<&str>) -> &'static str {
    let countries: Vec<String> = countries.iter().map(ToString::to_string).collect();
    find_post_language(&countries, language)
}

#[test]
fn find_language_of_buyers() {
    assert_eq!(find(&["DE", "US"], Some("en")), "German");
    assert_eq!(find(&["US"], Some("de")), "English");
    assert_eq!(find(&["BE"], Some("fr")), "French");
    assert_eq!(find(&["BE"], Some("en")), "Dutch");
    assert_eq!(find(&["GR"], None), "English");
    assert_eq!(find(&[], Some("it")), "Italian");
    assert_eq!(find(&[], None), "English");
}

fn build_brand(country: &str, site_language: Option<&str>) -> BrandProfile {
    BrandProfile {
        details: BrandDetails {
            step: SetupStep::Done,
            language: site_language.map(str::to_string),
            ..BrandDetails::default()
        },
        countries: vec![country.to_string()],
        ..BrandProfile::default()
    }
}

fn move_to(brand: &BrandProfile, country: &str) -> BrandProfile {
    BrandProfile {
        writing: brand
            .writing
            .clone()
            .or_else(|| brand.build_first_writing()),
        countries: vec![country.to_string()],
        ..brand.clone()
    }
}

fn set_language(brand: &BrandProfile, code: &str) -> BrandProfile {
    BrandProfile {
        writing: Some(brand.build_writing(code)),
        ..brand.clone()
    }
}

#[test]
fn write_in_chosen_language() {
    let spanish = set_language(&build_brand("US", Some("en")), "es");
    assert_eq!(spanish.find_writing_name(), "Spanish");
    assert_eq!(spanish.find_wanted_code(), None);
    let english = set_language(&build_brand("DE", None), "en");
    assert_eq!(english.find_writing_name(), "English");
    assert_eq!(english.find_wanted_code(), None);
}

#[test]
fn show_language_after_move() {
    let old = build_brand("US", Some("de"));
    assert_eq!(old.find_shown_code(), Some("en"));
    let moved = move_to(&old, "DE");
    assert_eq!(moved.find_writing_name(), "English");
    assert_eq!(moved.find_wanted_code(), Some("de"));
    let same = set_language(&moved, "en");
    assert_eq!(same.find_wanted_code(), None);
    let french = move_to(&same, "BE");
    assert_eq!(french.find_wanted_code(), Some("nl"));
    let back = move_to(&set_language(&french, "en"), "DE");
    assert_eq!(back.find_wanted_code(), None);
    let german = set_language(&moved, "de");
    assert_eq!(german.find_writing_name(), "German");
    assert_eq!(move_to(&german, "US").find_wanted_code(), Some("en"));
    assert_eq!(move_to(&german, "GR").find_wanted_code(), None);
}

#[test]
fn use_country_in_setup() {
    let mut brand = build_brand("US", Some("fr"));
    brand.details.step = SetupStep::Check;
    assert_eq!(brand.build_first_writing(), None);
    brand.countries = vec!["BE".into()];
    assert_eq!(brand.find_shown_code(), Some("fr"));
    brand.countries = Vec::new();
    brand.details.language = None;
    assert_eq!(brand.find_shown_code(), None);
}
