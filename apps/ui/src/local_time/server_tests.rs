use super::super::read_day;
use super::*;

fn build_day(month: u32, date: u32) -> Day {
    Day {
        year: 2026,
        month,
        date,
    }
}

#[test]
fn use_day_of_person() {
    let time = read_time("2026-12-24T02:00:00Z").expect("The time is not valid.");
    let moment = build_moment(time, Tz::America__New_York);
    assert_eq!((moment.day, moment.hour), (build_day(12, 23), 21));
    let moment = build_moment(time, Tz::Asia__Tokyo);
    assert_eq!((moment.day, moment.hour), (build_day(12, 24), 11));
}

#[test]
fn read_days_without_time() {
    assert_eq!(read_day("2026-08-08"), Some(build_day(8, 8)));
    assert_eq!(read_day("2026-08-08T03:14:00Z"), Some(build_day(8, 8)));
    assert_eq!(read_day("2026-08-08T03:14"), Some(build_day(8, 8)));
    assert_eq!(read_day("soon"), None);
}

#[test]
fn find_times_that_ended() {
    assert!(is_time_over("2020-01-01T00:00:00Z"));
    assert!(!is_time_over("2999-01-01T00:00:00Z"));
    assert!(!is_time_over("soon"));
}
