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
