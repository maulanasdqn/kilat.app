use std::time::Duration;

use async_trait::async_trait;
use uuid::Uuid;

use super::rate_window::RateWindow;
use crate::domain::entity::RateLimitDetails;
use crate::domain::port::{RateLimiter, Result};

const TENANT_WINDOW: Duration = Duration::from_secs(60);

pub struct MemoryRateLimiter {
    window: RateWindow,
}

impl Default for MemoryRateLimiter {
    fn default() -> Self {
        Self {
            window: RateWindow::new(TENANT_WINDOW),
        }
    }
}

fn to_limit(limit_rpm: i32) -> u32 {
    u32::try_from(limit_rpm).unwrap_or_default()
}

#[async_trait]
impl RateLimiter for MemoryRateLimiter {
    async fn try_take_rate_limit(&self, tenant_id: &Uuid, limit_rpm: i32) -> Result<bool> {
        Ok(self
            .window
            .try_take(&tenant_id.to_string(), to_limit(limit_rpm)))
    }

    async fn get_rate_limit(&self, tenant_id: &Uuid, limit_rpm: i32) -> Result<RateLimitDetails> {
        let usage = self.window.find_usage(&tenant_id.to_string());
        let remaining = i64::from(limit_rpm) - i64::from(usage.count);
        let reset_after = i64::try_from(usage.reset_after.as_secs()).unwrap_or_default();
        Ok(RateLimitDetails {
            limit: limit_rpm,
            remaining: remaining.max(0),
            reset_epoch: chrono::Utc::now().timestamp() + reset_after,
        })
    }
}
