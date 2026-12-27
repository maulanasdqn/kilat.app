use super::*;

#[test]
fn list_months_over_year() {
    let month = CustomerMonth::read("2026-12").expect("The month was not read.");
    assert_eq!(month.find_next().to_string(), "2027-01");
    assert_eq!(month.find_previous().to_string(), "2026-11");
    let (from, to) = month.get_span();
    assert_eq!(CustomerMonth::build(from), month);
    assert_eq!(CustomerMonth::build(to), month.find_next());
}

#[test]
fn reject_wrong_months() {
    for text in ["", "2026", "2026-13", "2026-11-01", "November"] {
        assert!(CustomerMonth::read(text).is_err(), "{text}");
    }
}
