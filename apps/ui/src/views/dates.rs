use crate::clock::format_clock;
use crate::local_time::list_last_days;
use crate::local_time::read_day;
use crate::local_time::read_moment;
use crate::local_time::Day;
use crate::local_time::Moment;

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

fn format_day(day: Day, this_year: Option<i32>) -> Option<String> {
    let place = usize::try_from(day.month.checked_sub(1)?).ok()?;
    let name = MONTHS.get(place)?;
    if this_year == Some(day.year) {
        return Some(format!("{name} {}", day.date));
    }
    Some(format!("{name} {}, {}", day.date, day.year))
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

pub fn format_moment(timestamp: &str) -> Option<String> {
    format_near_moment(read_moment(timestamp)?, list_last_days())
}

#[cfg(test)]
#[path = "dates_tests.rs"]
mod tests;
