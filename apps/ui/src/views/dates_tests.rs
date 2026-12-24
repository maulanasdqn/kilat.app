use super::*;

const DAY: Day = Day {
    year: 2026,
    month: 12,
    date: 3,
};

#[test]
fn format_date_as_words() {
    assert_eq!(
        format_date("2026-08-08T03:14:00Z").as_deref(),
        Some("August 8, 2026")
    );
    assert_eq!(format_date("2026-13-08"), None);
    assert_eq!(format_date("soon"), None);
}

#[test]
fn hide_year_of_today() {
    let write = |year| format_day(DAY, Some(year)).unwrap_or_default();
    assert_eq!(write(2026), "December 3");
    assert_eq!(write(2027), "December 3, 2026");
}
