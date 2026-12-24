use std::sync::atomic::Ordering;
use tracing::info;
use uuid::Uuid;

use crate::domain::entity::{Job, ScrapeJobRequest, ScrapeJobResult};
use crate::domain::error::DomainError;
use crate::domain::job_status::JobStatus;

use super::worker::Worker;
use super::worker_exec::compute_cache_key;

impl Worker {
    pub(super) async fn run_job(&self, job_id: Uuid) -> Result<(), DomainError> {
        let job = self
            .job_repo
            .find_by_id(job_id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("job {job_id}")))?;
        if job.status != JobStatus::Pending {
            self.queue.ack(job_id).await?;
            return Ok(());
        }
        let request: ScrapeJobRequest = serde_json::from_value(job.request.clone())
            .map_err(|e| DomainError::InvalidInput(format!("malformed job request: {e}")))?;
        let cache_key = compute_cache_key(&request);
        if let Ok(Some(cached)) = self.response_cache.get(&cache_key).await {
            info!("job {job_id} served from cache");
            return self.complete_from_cache(job_id, &job, &cached).await;
        }
        if !self.domain_throttle.try_take_request(&request.url) {
            return self.schedule_throttled_job(&job, &request.url).await;
        }
        if let Some(result) = self.find_coalesced_result(&cache_key).await {
            info!("job {job_id} coalesced from in-flight result");
            return self.complete_from_cache(job_id, &job, &result).await;
        }
        self.metrics.cache_misses.fetch_add(1, Ordering::Relaxed);
        self.run_scrape(job_id, &job, &request).await
    }

    async fn schedule_throttled_job(&self, job: &Job, url: &str) -> Result<(), DomainError> {
        let job_id = job.id;
        self.queue.ack(job_id).await?;
        let delay = self.domain_throttle.get_domain_delay(url);
        let run_at = get_epoch_secs() + delay;
        self.queue.schedule(job_id, run_at, job.priority).await?;
        self.metrics
            .domain_throttled
            .fetch_add(1, Ordering::Relaxed);
        info!("job {job_id} domain-throttled, rescheduled in {delay}s");
        Ok(())
    }

    async fn find_coalesced_result(&self, cache_key: &str) -> Option<ScrapeJobResult> {
        let is_acquired = self.dedup.try_acquire(cache_key).await.unwrap_or(true);
        if is_acquired {
            return None;
        }
        self.metrics.dedup_coalesced.fetch_add(1, Ordering::Relaxed);
        self.dedup
            .wait_for_result(cache_key, self.response_cache.as_ref())
            .await
            .ok()
            .flatten()
    }
}

fn get_epoch_secs() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}
