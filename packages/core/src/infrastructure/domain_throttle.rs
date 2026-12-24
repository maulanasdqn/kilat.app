use std::time::Duration;

use super::rate_window::RateWindow;

const THROTTLE_WINDOW: Duration = Duration::from_secs(60);
const THROTTLE_DELAY_SECS: f64 = 5.0;

pub struct DomainThrottle {
    window: RateWindow,
    max_rpm: u32,
}

impl DomainThrottle {
    pub fn new(max_rpm: u32) -> Self {
        Self {
            window: RateWindow::new(THROTTLE_WINDOW),
            max_rpm,
        }
    }

    pub fn extract_domain(url: &str) -> Option<String> {
        let after_scheme = url.split("://").nth(1)?;
        let host_port = after_scheme.split('/').next()?;
        let host = host_port.split(':').next()?;
        if host.is_empty() {
            return None;
        }
        Some(host.to_lowercase())
    }

    pub fn try_take_request(&self, url: &str) -> bool {
        let Some(domain) = Self::extract_domain(url) else {
            return true;
        };

        self.window.try_take(&domain, self.max_rpm)
    }

    pub fn get_domain_delay(&self, url: &str) -> f64 {
        let _ = url;
        THROTTLE_DELAY_SECS
    }
}

#[cfg(test)]
#[path = "domain_throttle_tests.rs"]
mod tests;
