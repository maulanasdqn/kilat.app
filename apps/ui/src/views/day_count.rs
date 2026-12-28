use crate::local_time::list_last_days;
use crate::local_time::Day;

const ERA_DAYS: i64 = 146_097;
const ERA_YEARS: i64 = 400;

pub fn count_days(day: Day) -> i64 {
    let year = i64::from(day.year) - i64::from(day.month <= 2);
    let month = i64::from((day.month + 9) % 12);
    let days = (153 * month + 2) / 5 + i64::from(day.date) - 1;
    year * 365 + year.div_euclid(4) - year.div_euclid(100) + year.div_euclid(ERA_YEARS) + days
}

pub fn build_day(count: i64) -> Option<Day> {
    let (era, rest) = (count.div_euclid(ERA_DAYS), count.rem_euclid(ERA_DAYS));
    let year = (rest - rest / 1_460 + rest / 36_524 - rest / 146_096) / 365;
    let days = rest - (365 * year + year / 4 - year / 100);
    let month = (5 * days + 2) / 153;
    let date = days - (153 * month + 2) / 5 + 1;
    let month = if month < 10 { month + 3 } else { month - 9 };
    let year = year + era * ERA_YEARS + i64::from(month <= 2);
    Some(Day {
        year: i32::try_from(year).ok()?,
        month: u32::try_from(month).ok()?,
        date: u32::try_from(date).ok()?,
    })
}

pub fn find_today() -> Option<Day> {
    let [today, _] = list_last_days();
    today
}

pub fn write_day(day: Day) -> String {
    format!("{:04}-{:02}-{:02}", day.year, day.month, day.date)
}

pub fn find_week_place(day: Day) -> usize {
    usize::try_from((count_days(day) + 2).rem_euclid(7)).unwrap_or_default()
}

pub fn move_month(day: Day, is_next: bool) -> Day {
    let (year, month) = match (day.month, is_next) {
        (12, true) => (day.year + 1, 1),
        (1, false) => (day.year - 1, 12),
        (month, true) => (day.year, month + 1),
        (month, false) => (day.year, month - 1),
    };
    let date = 1;
    Day { year, month, date }
}

pub fn list_month_days(month: Day) -> Vec<Day> {
    let first = Day { date: 1, ..month };
    let days = count_days(first)..count_days(move_month(first, true));
    days.filter_map(build_day).collect()
}

#[cfg(test)]
#[path = "day_count_tests.rs"]
mod tests;
