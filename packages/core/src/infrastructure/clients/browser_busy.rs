use std::time::Duration;

use reqwest::StatusCode;

pub const BUSY_TRIES: usize = 24;
const MAX_PAUSE_SECS: u64 = 30;

pub fn find_busy_pause(status: StatusCode, retry_after: Option<&str>) -> Option<Duration> {
    if status != StatusCode::SERVICE_UNAVAILABLE {
        return None;
    }
    let seconds = retry_after?.trim().parse::<u64>().ok()?;
    Some(Duration::from_secs(seconds.min(MAX_PAUSE_SECS)))
}

#[cfg(test)]
#[path = "browser_busy_tests.rs"]
mod tests;
