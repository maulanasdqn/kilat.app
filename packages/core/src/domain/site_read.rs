use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

const RUN_MINUTES: i64 = 2;
pub const MISSING_SITE: &str =
    "We could not read this website. Check the address, or tell us what you sell.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteRead {
    pub address: String,
    pub started_at: DateTime<Utc>,
    pub problem: Option<String>,
}

impl SiteRead {
    pub fn build(address: &str) -> Self {
        Self {
            address: address.to_string(),
            started_at: Utc::now(),
            problem: None,
        }
    }

    pub fn is_running(&self, now: DateTime<Utc>) -> bool {
        self.problem.is_none() && now - self.started_at < Duration::minutes(RUN_MINUTES)
    }

    pub fn find_problem(&self, now: DateTime<Utc>) -> Option<String> {
        if self.is_running(now) {
            return None;
        }
        let problem = self.problem.as_deref().unwrap_or(MISSING_SITE);
        Some(problem.to_string())
    }
}

#[cfg(test)]
#[path = "site_read_tests.rs"]
mod tests;
