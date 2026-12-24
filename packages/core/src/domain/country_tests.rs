use super::*;

#[test]
fn read_codes_in_capitals() {
    let found = validate_countries(["us", " DE ", "US"].into_iter());
    assert_eq!(found.ok(), Some(vec!["US".to_string(), "DE".to_string()]));
}

#[test]
fn reject_bad_country_lists() {
    assert!(validate_countries(["EU"].into_iter()).is_err());
    assert!(validate_countries(["US", "DE", "FR", "IT"].into_iter()).is_err());
}

#[test]
fn close_sources_by_country() {
    let list = |codes: &[&str]| {
        let codes: Vec<String> = codes.iter().map(|code| (*code).to_string()).collect();
        list_closed_sources(&codes, None)
    };
    assert_eq!(list(&["US"]), ["tokopedia", "lazada"]);
    assert!(list(&["US", "ID"]).is_empty());
    assert_eq!(list(&[]), ["tokopedia", "lazada"]);
    assert!(list_closed_sources(&[], Some("lazada")).is_empty());
}
