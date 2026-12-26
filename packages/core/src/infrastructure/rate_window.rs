use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const PRUNE_AT_KEYS: usize = 10_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowUsage {
    pub count: u32,
    pub reset_after: Duration,
}

pub struct RateWindow {
    length: Duration,
    counts: Mutex<HashMap<String, (Instant, u32)>>,
}

impl RateWindow {
    pub fn new(length: Duration) -> Self {
        Self {
            length,
            counts: Mutex::new(HashMap::new()),
        }
    }

    pub fn try_take(&self, key: &str, limit: u32) -> bool {
        self.try_take_at(key, limit, Instant::now())
    }

    pub fn find_usage(&self, key: &str) -> WindowUsage {
        self.find_usage_at(key, Instant::now())
    }

    pub fn delete_usage(&self, key: &str) {
        let counts = self.counts.lock();
        let mut counts = counts.unwrap_or_else(std::sync::PoisonError::into_inner);
        counts.remove(key);
    }

    pub(crate) fn try_take_at(&self, key: &str, limit: u32, now: Instant) -> bool {
        let mut counts = self
            .counts
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if counts.len() >= PRUNE_AT_KEYS {
            counts.retain(|_, (start, _)| now.duration_since(*start) < self.length);
        }
        let entry = counts.entry(key.to_string()).or_insert((now, 0));
        if now.duration_since(entry.0) >= self.length {
            *entry = (now, 0);
        }
        entry.1 += 1;
        entry.1 <= limit
    }

    pub(crate) fn find_usage_at(&self, key: &str, now: Instant) -> WindowUsage {
        let counts = self
            .counts
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        match counts.get(key) {
            Some((start, count)) if now.duration_since(*start) < self.length => WindowUsage {
                count: *count,
                reset_after: self.length.saturating_sub(now.duration_since(*start)),
            },
            _ => WindowUsage {
                count: 0,
                reset_after: self.length,
            },
        }
    }
}

#[cfg(test)]
#[path = "rate_window_tests.rs"]
mod tests;
