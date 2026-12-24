const DATE_CHARS: usize = 10;
#[cfg(target_arch = "wasm32")]
const DAY_MILLIS: f64 = 86_400_000.0;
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Day {
    year: u32,
    month: u32,
    date: u32,
}

fn read_written_day(timestamp: &str) -> Option<Day> {
    let mut parts = timestamp.get(..DATE_CHARS)?.split('-');
    let mut read_part = || parts.next()?.parse().ok();
    Some(Day {
        year: read_part()?,
        month: read_part()?,
        date: read_part()?,
    })
}

#[cfg(target_arch = "wasm32")]
fn read_local_day(time: &js_sys::Date) -> Day {
    Day {
        year: time.get_full_year(),
        month: time.get_month() + 1,
        date: time.get_date(),
    }
}

#[cfg(target_arch = "wasm32")]
fn read_day(timestamp: &str) -> Option<Day> {
    let written = read_written_day(timestamp)?;
    if timestamp.len() == DATE_CHARS {
        return Some(written);
    }
    let time = js_sys::Date::new(&timestamp.into());
    if time.get_time().is_nan() {
        return Some(written);
    }
    Some(read_local_day(&time))
}

#[cfg(not(target_arch = "wasm32"))]
fn read_day(timestamp: &str) -> Option<Day> {
    read_written_day(timestamp)
}

#[cfg(target_arch = "wasm32")]
fn get_this_year() -> Option<u32> {
    Some(js_sys::Date::new_0().get_full_year())
}

#[cfg(not(target_arch = "wasm32"))]
fn get_this_year() -> Option<u32> {
    None
}

fn format_day(day: Day, this_year: Option<u32>) -> Option<String> {
    let place = usize::try_from(day.month.checked_sub(1)?).ok()?;
    let name = MONTHS.get(place)?;
    if this_year == Some(day.year) {
        return Some(format!("{name} {}", day.date));
    }
    Some(format!("{name} {}, {}", day.date, day.year))
}

#[cfg(target_arch = "wasm32")]
pub fn is_time_over(timestamp: &str) -> bool {
    js_sys::Date::new(&timestamp.into()).get_time() <= js_sys::Date::now()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn is_time_over(_timestamp: &str) -> bool {
    false
}

pub fn format_date(timestamp: &str) -> Option<String> {
    format_day(read_day(timestamp)?, get_this_year())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Moment {
    day: Day,
    hour: u32,
    minute: u32,
}

#[cfg(target_arch = "wasm32")]
fn read_moment(timestamp: &str) -> Option<Moment> {
    let time = js_sys::Date::new(&timestamp.into());
    (!time.get_time().is_nan()).then(|| Moment {
        day: read_local_day(&time),
        hour: time.get_hours(),
        minute: time.get_minutes(),
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn read_moment(timestamp: &str) -> Option<Moment> {
    let mut parts = timestamp.get(DATE_CHARS + 1..)?.split(':');
    Some(Moment {
        day: read_written_day(timestamp)?,
        hour: parts.next()?.parse().ok()?,
        minute: parts.next()?.parse().ok()?,
    })
}

#[cfg(target_arch = "wasm32")]
fn list_last_days() -> [Option<Day>; 2] {
    let now = js_sys::Date::now();
    [now, now - DAY_MILLIS].map(|millis| {
        let time = js_sys::Date::new(&millis.into());
        Some(read_local_day(&time))
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn list_last_days() -> [Option<Day>; 2] {
    [None, None]
}

fn format_near_moment(moment: Moment, [today, yesterday]: [Option<Day>; 2]) -> Option<String> {
    let clock = format!("{}:{:02}", moment.hour, moment.minute);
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
