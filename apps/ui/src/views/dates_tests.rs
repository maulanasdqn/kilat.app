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

#[test]
fn show_look_day() {
    let moment = read_moment("2026-12-03T06:05:59Z").expect("The time is not valid.");
    let write = |days| format_near_moment(moment, days).unwrap_or_default();
    assert_eq!(write([Some(DAY), None]), "today at 6:05");
    let next = Day { date: 4, ..DAY };
    assert_eq!(write([Some(next), Some(DAY)]), "yesterday at 6:05");
    assert_eq!(write([Some(next), None]), "on December 3");
    assert_eq!(format_moment("soon"), None);
}

#[test]
fn show_recent_day() {
    let write = |day: Day| format_near_day(DAY, day).unwrap_or_default();
    assert_eq!(write(DAY), "today");
    assert_eq!(write(Day { date: 4, ..DAY }), "yesterday");
    assert_eq!(write(Day { date: 9, ..DAY }), "on Thursday");
    assert_eq!(write(Day { date: 10, ..DAY }), "on December 3");
    let next_year = Day {
        year: 2027,
        month: 1,
        date: 20,
    };
    assert_eq!(write(next_year), "on December 3, 2026");
}
