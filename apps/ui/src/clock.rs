use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;

use dioxus::prelude::*;

use crate::api::page_cookies::has_page_cookie;

const NOON: u32 = 12;
const CLOCK_SCRIPT: &str = "const isHalf = Boolean(Intl.DateTimeFormat(undefined, \
    { hour: 'numeric' }).resolvedOptions().hour12); \
    const zone = Intl.DateTimeFormat().resolvedOptions().timeZone; \
    const rows = { 'kilat-clock': isHalf ? 12 : 24, 'kilat-zone': zone || 'UTC' }; \
    for (const [name, value] of Object.entries(rows)) \
    document.cookie = `${name}=${value}; path=/; max-age=31536000; samesite=lax; secure`; \
    return isHalf;";
pub const CLOCK_COOKIE: &str = "kilat-clock";

static IS_HALF_DAY: AtomicBool = AtomicBool::new(false);

fn has_half_day_cookie() -> bool {
    has_page_cookie(CLOCK_COOKIE, "12")
}

fn is_half_day() -> bool {
    if cfg!(feature = "server") {
        return has_half_day_cookie();
    }
    IS_HALF_DAY.load(Ordering::Relaxed)
}

pub fn install_clock() {
    let is_half_day = use_server_cached(has_half_day_cookie);
    use_hook(|| {
        if !cfg!(feature = "server") {
            IS_HALF_DAY.store(is_half_day, Ordering::Relaxed);
        }
    });
}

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
    let half_day = is_half_day().then(|| format_half_day(time)).flatten();
    half_day.unwrap_or_else(|| time.to_string())
}

#[cfg(test)]
#[path = "clock_tests.rs"]
mod tests;
