use super::*;
use crate::views::day_count::build_day;

const TODAY: Day = Day {
    year: 2026,
    month: 12,
    date: 28,
};

fn build_after(count: i64, is_open: bool) -> DayWords {
    let day = build_day(count_days(TODAY) + count).unwrap();
    build_words((day, TODAY), is_open)
}

#[test]
fn show_late_and_today() {
    let words = build_after(-2, true);
    assert_eq!(words.text, "2 days late");
    assert_eq!(words.format_full(), "December 26, 2 days late");
    assert_eq!(words.turn, DayTurn::Late);
    assert_eq!(build_after(-1, true).text, "1 day late");
    assert_eq!(build_after(0, true).turn, DayTurn::Today);
    assert_eq!(build_after(1, true).text, "Tomorrow");
    let later = build_after(7, true);
    assert_eq!(
        (later.text.as_str(), later.turn),
        ("January 4", DayTurn::Other)
    );
}

#[test]
fn hide_late_of_closed() {
    let words = build_after(-2, false);
    assert_eq!(
        (words.text.as_str(), words.turn),
        ("December 26", DayTurn::Other)
    );
    assert_eq!(build_after(0, false).text, "December 28");
}

#[test]
fn show_far_year() {
    assert_eq!(build_after(200, true).text, "July 16, 2027");
    assert_eq!(build_after(-400, false).text, "November 23, 2025");
}
