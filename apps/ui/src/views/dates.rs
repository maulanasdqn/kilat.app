const DATE_CHARS: usize = 10;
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

pub fn format_date(timestamp: &str) -> Option<String> {
    format_day(read_day(timestamp)?, get_this_year())
}

#[cfg(test)]
#[path = "dates_tests.rs"]
mod tests;
