use chrono::DateTime;
use chrono::Datelike;
use chrono::TimeDelta;
use chrono::Timelike;
use chrono::Utc;
use chrono_tz::Tz;

use super::Day;
use super::Moment;
use super::ZONE_COOKIE;
use crate::api::page_cookies::find_page_cookie;

fn find_zone() -> Option<Tz> {
    find_page_cookie(ZONE_COOKIE)?.parse().ok()
}

fn build_moment(time: DateTime<Utc>, zone: Tz) -> Moment {
    let time = time.with_timezone(&zone);
    Moment {
        day: Day {
            year: time.year(),
            month: time.month(),
            date: time.day(),
        },
        hour: time.hour(),
        minute: time.minute(),
    }
}

fn read_time(timestamp: &str) -> Option<DateTime<Utc>> {
    let time = DateTime::parse_from_rfc3339(timestamp).ok()?;
    Some(time.with_timezone(&Utc))
}

pub fn is_time_over(timestamp: &str) -> bool {
    read_time(timestamp).is_some_and(|time| time <= Utc::now())
}

pub fn read_moment(timestamp: &str) -> Option<Moment> {
    let zone = find_zone().unwrap_or(Tz::UTC);
    Some(build_moment(read_time(timestamp)?, zone))
}

pub fn list_last_days() -> [Option<Day>; 2] {
    let zone = find_zone();
    let now = Utc::now();
    [now, now - TimeDelta::days(1)].map(|time| Some(build_moment(time, zone?).day))
}

#[cfg(test)]
#[path = "server_tests.rs"]
mod tests;
