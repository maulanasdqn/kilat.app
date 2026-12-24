use std::sync::Arc;
use std::time::Duration;

use uuid::Uuid;

use crate::domain::entity::ScrapeJobResult;
use crate::domain::error::DomainError;
use crate::domain::port::{InflightLock, ResponseCache};

const POLL_INTERVAL: Duration = Duration::from_millis(200);
const MAX_WAIT: Duration = Duration::from_secs(120);

pub struct InflightDedup {
    lock: Arc<dyn InflightLock>,
}

impl InflightDedup {
    pub fn new(lock: Arc<dyn InflightLock>) -> Self {
        Self { lock }
    }

    pub async fn try_acquire(&self, url: &str, job_id: Uuid) -> Result<bool, DomainError> {
        self.lock.try_acquire(url, job_id).await
    }

    pub async fn release(&self, url: &str, job_id: Uuid) -> Result<(), DomainError> {
        self.lock.release(url, job_id).await
    }

    pub async fn wait_for_result(
        &self,
        url: &str,
        cache: &dyn ResponseCache,
    ) -> Result<Option<ScrapeJobResult>, DomainError> {
        let deadline = tokio::time::Instant::now() + MAX_WAIT;
        while tokio::time::Instant::now() < deadline {
            if let Some(result) = cache.get(url).await? {
                return Ok(Some(result));
            }
            if !self.lock.is_held(url).await.unwrap_or(false) {
                return cache.get(url).await;
            }
            tokio::time::sleep(POLL_INTERVAL).await;
        }
        Ok(None)
    }
}
