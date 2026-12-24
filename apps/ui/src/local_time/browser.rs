use js_sys::Date;

use super::Day;
use super::Moment;

const DAY_MILLIS: f64 = 86_400_000.0;

fn read_local_day(time: &Date) -> Option<Day> {
    Some(Day {
        year: i32::try_from(time.get_full_year()).ok()?,
        month: time.get_month() + 1,
        date: time.get_date(),
    })
}

pub fn is_time_over(timestamp: &str) -> bool {
    Date::new(&timestamp.into()).get_time() <= Date::now()
}

pub fn read_moment(timestamp: &str) -> Option<Moment> {
    let time = Date::new(&timestamp.into());
    if time.get_time().is_nan() {
        return None;
    }
    Some(Moment {
        day: read_local_day(&time)?,
        hour: time.get_hours(),
        minute: time.get_minutes(),
    })
}

pub fn list_last_days() -> [Option<Day>; 2] {
    let now = Date::now();
    [now, now - DAY_MILLIS].map(|millis| read_local_day(&Date::new(&millis.into())))
}
