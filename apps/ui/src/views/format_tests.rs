use super::*;

#[test]
fn format_count_uses_singular() {
    assert_eq!(format_noun_count(1, "ad"), "1 ad");
    assert_eq!(format_noun_count(1200, "ad"), "1,200 ads");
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
