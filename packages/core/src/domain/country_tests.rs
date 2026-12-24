use super::*;

#[test]
fn reads_codes_once_and_in_capitals() {
    let found = validate_countries(["us", " DE ", "US"].into_iter());
    assert_eq!(found.ok(), Some(vec!["US".to_string(), "DE".to_string()]));
}

#[test]
fn refuses_unknown_and_too_many_countries() {
    assert!(validate_countries(["EU"].into_iter()).is_err());
    assert!(validate_countries(["US", "DE", "FR", "IT"].into_iter()).is_err());
}

#[test]
fn closes_indonesian_sources_for_other_countries() {
    let list = |codes: &[&str]| {
        let codes: Vec<String> = codes.iter().map(|code| (*code).to_string()).collect();
        list_closed_sources(&codes)
    };
    assert_eq!(list(&["US"]), ["tokopedia", "lazada"]);
    assert!(list(&["US", "ID"]).is_empty());
    assert!(list(&[]).is_empty());
}
