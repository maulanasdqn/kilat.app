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
fn format_age_uses_units() {
    assert_eq!(format_age(12), "12d");
    assert_eq!(format_age(95), "3mo");
    assert_eq!(format_age(365), "1yr");
    assert_eq!(format_age(860), "2yr 4mo");
}
