use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;

use dioxus::prelude::*;

const NOON: u32 = 12;
const CLOCK_SCRIPT: &str = "return Boolean(Intl.DateTimeFormat(undefined, { hour: 'numeric' })\
    .resolvedOptions().hour12);";

static IS_HALF_DAY: AtomicBool = AtomicBool::new(false);

pub async fn load_clock() -> bool {
    if let Ok(is_half_day) = document::eval(CLOCK_SCRIPT).join::<bool>().await {
        IS_HALF_DAY.store(is_half_day, Ordering::Relaxed);
    }
    IS_HALF_DAY.load(Ordering::Relaxed)
}

fn format_half_day(time: &str) -> Option<String> {
    let (hour, minute) = time.split_once(':')?;
    let hour: u32 = hour.parse().ok()?;
    let half = if hour < NOON { "AM" } else { "PM" };
    let hour = match hour % NOON {
        0 => NOON,
        hour => hour,
    };
    Some(format!("{hour}:{minute} {half}"))
}

pub fn format_clock(time: &str) -> String {
    let is_half_day = IS_HALF_DAY.load(Ordering::Relaxed);
    let half_day = is_half_day.then(|| format_half_day(time)).flatten();
    half_day.unwrap_or_else(|| time.to_string())
}

#[cfg(test)]
#[path = "clock_tests.rs"]
mod tests;
