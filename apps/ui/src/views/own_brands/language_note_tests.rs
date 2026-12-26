use super::*;

fn build_details(language: &str, left_out: &[&str]) -> BrandDetails {
    BrandDetails {
        language: Some(language.to_string()),
        left_out: left_out.iter().map(ToString::to_string).collect(),
        ..BrandDetails::default()
    }
}

#[test]
fn show_new_language() {
    let pair = (
        &build_details("en", &["cheap"]),
        &build_details("de", &["cheap"]),
    );
    assert_eq!(find_old_language(None, pair), Some("en".to_string()));
}

#[test]
fn hide_same_language() {
    let pair = (
        &build_details("en", &["cheap"]),
        &build_details("en", &["cheap"]),
    );
    assert_eq!(find_old_language(None, pair), None);
}

#[test]
fn hold_first_language() {
    let pair = (
        &build_details("de", &["cheap"]),
        &build_details("fr", &["cheap"]),
    );
    let old = find_old_language(Some("en".to_string()), pair);
    assert_eq!(old, Some("en".to_string()));
}

#[test]
fn hide_old_language() {
    let pair = (
        &build_details("de", &["cheap"]),
        &build_details("en", &["cheap"]),
    );
    assert_eq!(find_old_language(Some("en".to_string()), pair), None);
}

#[test]
fn hide_after_words() {
    let pair = (
        &build_details("de", &["cheap"]),
        &build_details("de", &["cheap", "billig"]),
    );
    assert_eq!(find_old_language(Some("en".to_string()), pair), None);
}
