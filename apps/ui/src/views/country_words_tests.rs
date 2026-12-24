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
fn names_the_countries_in_a_sentence() {
    let all = build_countries(&[("US", "United States"), ("DE", "Germany"), ("FR", "France")]);
    assert_eq!(format_countries(&all[..1]), "the United States");
    assert_eq!(
        format_countries(&all),
        "the United States, Germany and France"
    );
    assert_eq!(format_countries(&[]), "all countries");
}

#[test]
fn button_names_one_country_or_counts_them() {
    let all = build_countries(&[("US", "United States"), ("DE", "Germany")]);
    assert_eq!(
        format_country_action(&all[..1]),
        "Show ads in the United States"
    );
    assert_eq!(format_country_action(&all), "Show ads in 2 countries");
}

#[test]
fn few_ads_line_fits_the_count() {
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
fn search_reads_the_name_and_the_code() {
    let all = build_countries(&[("US", "United States"), ("AU", "Australia")]);
    assert_eq!(list_country_matches(&all, " us ").len(), 2);
    assert_eq!(list_country_matches(&all, "united")[0].code, "US");
    assert_eq!(list_country_matches(&all, "").len(), 2);
}
