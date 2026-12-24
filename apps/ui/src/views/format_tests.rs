use super::*;

#[test]
fn format_count_uses_singular() {
    assert_eq!(format_noun_count(1, "ad"), "1 ad");
    assert_eq!(format_noun_count(1200, "ad"), "1,200 ads");
}

#[test]
fn format_change_shows_sign() {
    assert_eq!(format_change(3), "+3");
    assert_eq!(format_change(-2), "-2");
    assert_eq!(format_change(0), "0");
}

#[test]
fn format_age_as_words() {
    assert_eq!(format_age_words(1), "1 day");
    assert_eq!(format_age_words(70), "2 months");
    assert_eq!(format_age_words(364), "12 months");
    assert_eq!(format_age_words(800), "2 years");
}

#[test]
fn format_price_with_sign() {
    assert_eq!(format_price(Some(3900), "USD"), "$39.00");
    assert_eq!(format_price(Some(3900), "EUR"), "€39.00");
    assert_eq!(format_price(Some(120_549), "GBP"), "£1,205.49");
    assert_eq!(format_price(Some(3900), "CAD"), "39.00\u{a0}CAD");
    assert_eq!(format_price(Some(3900), "JPY"), "3,900\u{a0}JPY");
}

#[test]
fn format_count_at_limit() {
    assert_eq!(format_limit_count(249), "249");
    assert_eq!(format_limit_count(253), "250 or more");
}
