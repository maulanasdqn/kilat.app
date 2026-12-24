use super::*;

fn build_countries(rows: &[(&str, &str)]) -> Vec<Country> {
    rows.iter()
        .map(|(code, name)| Country {
            code: (*code).to_string(),
            name: (*name).to_string(),
        })
        .collect()
}

#[test]
fn format_country_sentence() {
    let all = build_countries(&[("US", "United States"), ("DE", "Germany"), ("FR", "France")]);
    assert_eq!(format_countries(&all[..1]), "the United States");
    assert_eq!(
        format_countries(&all),
        "the United States, Germany and France"
    );
    assert_eq!(format_countries(&[]), "all countries");
}

#[test]
fn format_country_button() {
    let all = build_countries(&[("US", "United States"), ("DE", "Germany")]);
    assert_eq!(
        format_country_action(&all[..1]),
        "Show ads in the United States"
    );
    assert_eq!(format_country_action(&all), "Show ads in 2 countries");
}

#[test]
fn format_few_ads_line() {
    let us = build_countries(&[("US", "United States")]);
    assert_eq!(
        format_few_ads(1, &us),
        "Only 1 ad fits in the United States"
    );
    assert_eq!(
        format_few_ads(2, &us),
        "Only 2 ads fit in the United States"
    );
}

#[test]
fn match_name_and_code() {
    let all = build_countries(&[("US", "United States"), ("AU", "Australia")]);
    assert_eq!(list_country_matches(&all, " us ").len(), 2);
    assert_eq!(list_country_matches(&all, "united")[0].code, "US");
    assert_eq!(list_country_matches(&all, "").len(), 2);
}

#[test]
fn format_code_as_name() {
    let known = build_countries(&[("DE", "Germany")]);
    assert_eq!(format_country_code("DE", &known), "Germany");
    assert_eq!(format_country_code("JP", &known), "JP");
}
