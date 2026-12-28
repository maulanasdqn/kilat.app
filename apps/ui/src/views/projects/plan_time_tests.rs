use super::*;
use crate::views::day_count::build_day;

fn compare_after(today: Day, count: i64) -> PlanTime {
    compare_days(build_day(count_days(today) + count).unwrap(), today)
}

#[test]
fn stop_week_on_sunday() {
    let monday = Day {
        year: 2026,
        month: 12,
        date: 28,
    };
    assert_eq!(compare_after(monday, -1), PlanTime::Late);
    assert_eq!(compare_after(monday, 0), PlanTime::Today);
    assert_eq!(compare_after(monday, 1), PlanTime::Week);
    assert_eq!(compare_after(monday, 6), PlanTime::Week);
    assert_eq!(compare_after(monday, 7), PlanTime::Later);
    let sunday = build_day(count_days(monday) + 6).unwrap();
    assert_eq!(compare_after(sunday, 1), PlanTime::Later);
}

#[test]
fn read_each_key() {
    for time in FILTER_TIMES {
        assert_eq!(find_time(time.get_key()), Some(time));
    }
    assert_eq!(find_time("later"), None);
}
