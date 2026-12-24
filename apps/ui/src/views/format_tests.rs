use super::*;

#[test]
fn noun_count_uses_the_singular_for_one() {
    assert_eq!(format_noun_count(1, "ad"), "1 ad");
    assert_eq!(format_noun_count(1200, "ad"), "1,200 ads");
}

#[test]
fn change_shows_a_plus_sign() {
    assert_eq!(format_change(3), "+3");
    assert_eq!(format_change(-2), "-2");
    assert_eq!(format_change(0), "0");
}

#[test]
fn age_uses_years_months_and_days() {
    assert_eq!(format_age(12), "12d");
    assert_eq!(format_age(95), "3mo");
    assert_eq!(format_age(365), "1yr");
    assert_eq!(format_age(860), "2yr 4mo");
}

#[test]
fn age_reads_as_words() {
    assert_eq!(format_age_words(1), "1 day");
    assert_eq!(format_age_words(70), "2 months");
    assert_eq!(format_age_words(364), "12 months");
    assert_eq!(format_age_words(800), "2 years");
}

#[test]
fn date_reads_as_words() {
    assert_eq!(
        format_date("2026-08-08T03:14:00Z").as_deref(),
        Some("August 8, 2026")
    );
    assert_eq!(format_date("2026-13-08"), None);
    assert_eq!(format_date("soon"), None);
}

#[test]
fn count_at_the_read_limit_says_or_more() {
    assert_eq!(format_limit_count(249), "249");
    assert_eq!(format_limit_count(253), "250 or more");
}

#[test]
fn sold_count_says_that_it_is_a_total() {
    assert_eq!(format_sold_total(Some(1200)), "1,200 sold in total");
    assert_eq!(format_sold_total(None), "No sales shown");
}
