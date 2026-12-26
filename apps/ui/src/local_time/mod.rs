#[cfg(target_arch = "wasm32")]
#[path = "browser.rs"]
mod place;
#[cfg(not(target_arch = "wasm32"))]
#[path = "server.rs"]
mod place;

pub use place::is_time_over;
pub use place::list_last_days;
pub use place::read_moment;

#[cfg(not(target_arch = "wasm32"))]
pub const ZONE_COOKIE: &str = "kilat-zone";
const DATE_CHARS: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Day {
    pub year: i32,
    pub month: u32,
    pub date: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moment {
    pub day: Day,
    pub hour: u32,
    pub minute: u32,
}

fn read_written_day(timestamp: &str) -> Option<Day> {
    let mut parts = timestamp.get(..DATE_CHARS)?.split('-');
    Some(Day {
        year: parts.next()?.parse().ok()?,
        month: parts.next()?.parse().ok()?,
        date: parts.next()?.parse().ok()?,
    })
}

pub fn read_day(timestamp: &str) -> Option<Day> {
    let written = read_written_day(timestamp)?;
    if timestamp.len() == DATE_CHARS {
        return Some(written);
    }
    Some(read_moment(timestamp).map_or(written, |moment| moment.day))
}
