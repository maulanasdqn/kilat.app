use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CircuitState {
    Closed,
    Open,
    HalfOpen,
}

pub struct CircuitBreaker {
    name: String,
    failure_count: AtomicU32,
    success_count: AtomicU32,
    failure_threshold: u32,
    success_threshold: u32,
    recovery_timeout: Duration,
    last_failure_epoch: AtomicU64,
}

impl CircuitBreaker {
    pub fn new(name: &str, failure_threshold: u32, recovery_timeout: Duration) -> Self {
        Self {
            name: name.to_string(),
            failure_count: AtomicU32::new(0),
            success_count: AtomicU32::new(0),
            failure_threshold,
            success_threshold: 2,
            recovery_timeout,
            last_failure_epoch: AtomicU64::new(0),
        }
    }

    pub fn state(&self) -> CircuitState {
        let failures = self.failure_count.load(Ordering::Relaxed);
        if failures < self.failure_threshold {
            return CircuitState::Closed;
        }

        let last_failure = self.last_failure_epoch.load(Ordering::Relaxed);
        let now = get_epoch_secs();
        let elapsed = now.saturating_sub(last_failure);

        if elapsed >= self.recovery_timeout.as_secs() {
            CircuitState::HalfOpen
        } else {
            CircuitState::Open
        }
    }

    pub fn is_call_permitted(&self) -> bool {
        match self.state() {
            CircuitState::Closed | CircuitState::HalfOpen => true,
            CircuitState::Open => false,
        }
    }

    pub fn record_success(&self) {
        match self.state() {
            CircuitState::HalfOpen => {
                let count = self.success_count.fetch_add(1, Ordering::Relaxed) + 1;
                if count >= self.success_threshold {
                    self.failure_count.store(0, Ordering::Relaxed);
                    self.success_count.store(0, Ordering::Relaxed);
                    tracing::info!("circuit breaker '{}' closed (recovered)", self.name);
                }
            }
            CircuitState::Closed => {
                self.failure_count.store(0, Ordering::Relaxed);
            }
            CircuitState::Open => {}
        }
    }

    pub fn record_failure(&self) {
        let was_half_open = self.state() == CircuitState::HalfOpen;
        self.success_count.store(0, Ordering::Relaxed);
        self.last_failure_epoch
            .store(get_epoch_secs(), Ordering::Relaxed);

        if was_half_open {
            self.failure_count
                .store(self.failure_threshold, Ordering::Relaxed);
            tracing::warn!(
                "circuit breaker '{}' reopened from half-open after failure",
                self.name
            );
        } else {
            let count = self.failure_count.fetch_add(1, Ordering::Relaxed) + 1;
            if count >= self.failure_threshold {
                tracing::warn!(
                    "circuit breaker '{}' opened after {count} failures",
                    self.name
                );
            }
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

fn get_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[cfg(test)]
#[path = "circuit_breaker_tests.rs"]
mod tests;
