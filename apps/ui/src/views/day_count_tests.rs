use super::*;

const NEW_YEAR: Day = Day {
    year: 2027,
    month: 1,
    date: 1,
};

#[test]
fn build_each_day_again() {
    let first = count_days(NEW_YEAR);
    for count in first - 60_000..first + 60_000 {
        let day = build_day(count).unwrap();
        assert_eq!(count_days(day), count, "{day:?}");
    }
    let last = build_day(first - 1).unwrap();
    assert_eq!(write_day(last), "2026-12-31");
}

#[test]
fn list_days_of_month() {
    assert_eq!(find_week_place(NEW_YEAR), 4);
    assert_eq!(list_month_days(NEW_YEAR).len(), 31);
    let february = move_month(NEW_YEAR, true);
    assert_eq!(list_month_days(february).len(), 28);
    let leap = Day {
        year: 2028,
        ..february
    };
    assert_eq!(list_month_days(leap).len(), 29);
    let december = move_month(NEW_YEAR, false);
    assert_eq!(write_day(december), "2026-12-01");
    assert_eq!(move_month(december, true), NEW_YEAR);
}
