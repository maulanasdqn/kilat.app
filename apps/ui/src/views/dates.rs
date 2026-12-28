use crate::clock::format_clock;
use crate::local_time::list_last_days;
use crate::local_time::read_day;
use crate::local_time::read_moment;
use crate::local_time::Day;
use crate::local_time::Moment;
use crate::views::day_count::count_days;

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

const WEEKDAYS: [&str; 7] = [
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
    "Monday",
    "Tuesday",
];

pub fn format_day(day: Day, this_year: Option<i32>) -> Option<String> {
    let place = usize::try_from(day.month.checked_sub(1)?).ok()?;
    let name = MONTHS.get(place)?;
    if this_year == Some(day.year) {
        return Some(format!("{name} {}", day.date));
    }
    Some(format!("{name} {}, {}", day.date, day.year))
}

pub fn format_month(timestamp: &str) -> Option<String> {
    let day = read_day(timestamp)?;
    let place = usize::try_from(day.month.checked_sub(1)?).ok()?;
    let name = MONTHS.get(place)?;
    let [today, _] = list_last_days();
    if today.is_some_and(|today| today.year == day.year) {
        return Some((*name).to_string());
    }
    Some(format!("{name} {}", day.year))
}

pub fn format_date(timestamp: &str) -> Option<String> {
    let [today, _] = list_last_days();
    format_day(read_day(timestamp)?, today.map(|day| day.year))
}

fn format_near_moment(moment: Moment, [today, yesterday]: [Option<Day>; 2]) -> Option<String> {
    let clock = format_clock(&format!("{}:{:02}", moment.hour, moment.minute));
    if today == Some(moment.day) {
        return Some(format!("today at {clock}"));
    }
    if yesterday == Some(moment.day) {
        return Some(format!("yesterday at {clock}"));
    }
    let day = format_day(moment.day, today.map(|day| day.year))?;
    Some(format!("on {day}"))
}

pub fn format_month_name(day: Day) -> &'static str {
    let place = usize::try_from(day.month).unwrap_or_default();
    let name = MONTHS.get(place.wrapping_sub(1));
    name.copied().unwrap_or_default()
}

pub fn format_weekday(day: Day) -> &'static str {
    let place = usize::try_from(count_days(day).rem_euclid(7));
    let name = place.ok().and_then(|place| WEEKDAYS.get(place));
    name.copied().unwrap_or_default()
}

fn format_near_day(day: Day, today: Day) -> Option<String> {
    let place = count_days(day);
    match count_days(today) - place {
        0 => Some("today".to_string()),
        1 => Some("yesterday".to_string()),
        2..=6 => Some(format!("on {}", format_weekday(day))),
        _ => Some(format!("on {}", format_day(day, Some(today.year))?)),
    }
}

pub fn format_days_ago(timestamp: &str) -> Option<String> {
    let [today, _] = list_last_days();
    let (day, today) = (read_day(timestamp)?, today?);
    match count_days(today) - count_days(day) {
        count @ 2..=6 => Some(format!("{count} days ago")),
        0 | 1 => format_near_day(day, today),
        _ => format_day(day, Some(today.year)),
    }
}

pub fn format_recent_day(timestamp: &str) -> Option<String> {
    let [today, _] = list_last_days();
    format_near_day(read_day(timestamp)?, today?)
}

pub fn format_moment(timestamp: &str) -> Option<String> {
    format_near_moment(read_moment(timestamp)?, list_last_days())
}

#[cfg(test)]
#[path = "dates_tests.rs"]
mod tests;
