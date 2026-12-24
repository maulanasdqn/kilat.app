use std::sync::atomic::Ordering;
use tracing::{error, info};
use uuid::Uuid;

use crate::domain::entity::{Job, ScrapeJobRequest, ScrapeJobResult};
use crate::domain::error::DomainError;
use crate::domain::job_status::JobStatus;

use super::amqp_message::get_epoch_now;
use super::worker::Worker;
use super::worker_exec::compute_cache_key;

const RESTORE_PAUSE_SECS: f64 = 30.0;
const RESTORE_PRIORITY: i16 = 5;

impl Worker {
    pub(super) async fn run_job(&self, job_id: Uuid) -> Result<(), DomainError> {
        let job = self
            .job_repo
            .find_by_id(job_id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("job {job_id}")))?;
        let is_done = matches!(
            job.status,
            JobStatus::Completed | JobStatus::Failed | JobStatus::Dead
        );
        if is_done {
            self.queue.ack(job_id).await?;
            return Ok(());
        }
        let request: ScrapeJobRequest = match serde_json::from_value(job.request.clone()) {
            Ok(request) => request,
            Err(error) => {
                let reason = format!("The job request is not valid: {error}");
                return self.stop_job(&job, &reason).await;
            }
        };
        let cache_key = compute_cache_key(&request);
        if let Ok(Some(cached)) = self.response_cache.get(&cache_key).await {
            info!("job {job_id} served from cache");
            return self.complete_from_cache(job_id, &job, &cached).await;
        }
        if !self.domain_throttle.try_take_request(&request.url) {
            return self.schedule_throttled_job(&job, &request.url).await;
        }
        if let Some(result) = self.find_coalesced_result(&cache_key, job_id).await {
            info!("job {job_id} coalesced from in-flight result");
            return self.complete_from_cache(job_id, &job, &result).await;
        }
        self.metrics.cache_misses.fetch_add(1, Ordering::Relaxed);
        self.run_scrape(job_id, &job, &request).await
    }

    pub(super) async fn restore_job(&self, job_id: Uuid, error: DomainError) {
        error!("Job {job_id} did not run: {error}");
        if !matches!(error, DomainError::NotFound(_)) {
            let run_at = get_epoch_now() + RESTORE_PAUSE_SECS;
            let saved = self.queue.schedule(job_id, run_at, RESTORE_PRIORITY).await;
            if let Err(error) = saved {
                error!("Job {job_id} did not go back to the queue: {error}");
                return;
            }
        }
        if let Err(error) = self.queue.ack(job_id).await {
            error!("The message of job {job_id} is still open: {error}");
        }
    }

    async fn schedule_throttled_job(&self, job: &Job, url: &str) -> Result<(), DomainError> {
        let job_id = job.id;
        self.queue.ack(job_id).await?;
        let delay = self.domain_throttle.get_domain_delay(url);
        let run_at = get_epoch_now() + delay;
        self.queue.schedule(job_id, run_at, job.priority).await?;
        self.metrics
            .domain_throttled
            .fetch_add(1, Ordering::Relaxed);
        info!("job {job_id} domain-throttled, rescheduled in {delay}s");
        Ok(())
    }

    async fn find_coalesced_result(
        &self,
        cache_key: &str,
        job_id: Uuid,
    ) -> Option<ScrapeJobResult> {
        let is_acquired = self
            .dedup
            .try_acquire(cache_key, job_id)
            .await
            .unwrap_or(true);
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
