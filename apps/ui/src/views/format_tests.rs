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
