use chrono::{DateTime, NaiveDate, TimeZone, Utc};

use super::{
    build_ad_weeks, build_launch_weeks, count_ad_countries, list_week_starts, AdSpan, FIGURE_WEEKS,
};

fn build_time(year: i32, month: u32, day: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(year, month, day, 12, 0, 0)
        .single()
        .expect("valid test time")
}

fn build_day(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).expect("valid test day")
}

#[test]
fn list_week_mondays() {
    let starts = list_week_starts(build_time(2026, 12, 27));
    assert_eq!(
        starts.len(),
        usize::try_from(FIGURE_WEEKS).expect("FIGURE_WEEKS must fit in usize")
    );
    assert_eq!(starts.last(), Some(&build_day(2026, 12, 21)));
    assert_eq!(starts.first(), Some(&build_day(2026, 10, 5)));
}

#[test]
fn build_ad_week_rows() {
    let now = build_time(2026, 12, 27);
    let spans = [
        AdSpan {
            start_order: build_time(2026, 12, 1),
            last_seen_at: build_time(2026, 12, 26),
            countries: Vec::new(),
        },
        AdSpan {
            start_order: build_time(2026, 12, 22),
            last_seen_at: build_time(2026, 12, 23),
            countries: Vec::new(),
        },
        AdSpan {
            start_order: build_time(2026, 11, 1),
            last_seen_at: build_time(2026, 11, 3),
            countries: Vec::new(),
        },
    ];
    let since = Some(build_time(2026, 7, 1));
    let weeks = build_ad_weeks(&spans, (since, now));
    let last = weeks.last().expect("build_ad_weeks must return 12 weeks");
    assert_eq!((last.live_count, last.started_count), (2, 1));
    let november = weeks
        .iter()
        .find(|week| week.week_start == build_day(2026, 10, 26));
    assert_eq!(november.map(|week| week.live_count), Some(1));
}

#[test]
fn start_at_first_visit() {
    let now = build_time(2026, 12, 27);
    let spans = [AdSpan {
        start_order: build_time(2026, 10, 1),
        last_seen_at: now,
        countries: Vec::new(),
    }];
    let since = Some(build_time(2026, 12, 16));
    let weeks = build_ad_weeks(&spans, (since, now));
    let starts: Vec<NaiveDate> = weeks.iter().map(|week| week.week_start).collect();
    assert_eq!(starts, [build_day(2026, 12, 14), build_day(2026, 12, 21)]);
    assert!(build_ad_weeks(&[], (None, now)).is_empty());
}

#[test]
fn build_launch_week_rows() {
    let now = build_time(2026, 12, 27);
    let launches = [
        build_time(2026, 12, 21),
        build_time(2026, 12, 27),
        build_time(2026, 12, 20),
    ];
    let weeks = build_launch_weeks(&launches, now);
    let counts: Vec<i64> = weeks.iter().rev().take(2).map(|week| week.count).collect();
    assert_eq!(counts, vec![2, 1]);
}

#[test]
fn count_countries_by_ad() {
    let span = |countries: &[&str]| AdSpan {
        start_order: build_time(2026, 12, 1),
        last_seen_at: build_time(2026, 12, 2),
        countries: countries.iter().map(|code| (*code).to_string()).collect(),
    };
    let spans = [span(&["us", "US", "ca"]), span(&["US"]), span(&[""])];
    let rows = count_ad_countries(&spans);
    let found: Vec<(&str, i64)> = rows
        .iter()
        .map(|row| (row.country.as_str(), row.ad_count))
        .collect();
    assert_eq!(found, vec![("US", 2), ("CA", 1)]);
}
