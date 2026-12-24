use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::atomic::Ordering;
use std::time::Duration;
use tracing::{error, warn};
use uuid::Uuid;

use crate::domain::entity::{Job, ScrapeJobRequest, ScrapeJobResult};
use crate::domain::error::DomainError;
use crate::domain::job_status::JobStatus;
use crate::infrastructure::webhook::JobOutcome;

use super::amqp_message::get_epoch_now;
use super::worker::Worker;

pub(super) const JOB_TIMEOUT: Duration = Duration::from_secs(75);

impl Worker {
    pub(super) fn get_backoff_secs(attempts: i32) -> f64 {
        match attempts {
            0 => 5.0,
            1 => 30.0,
            2 => 120.0,
            _ => 300.0,
        }
    }

    pub(super) async fn record_failure(
        &self,
        job_id: Uuid,
        job: &Job,
        error_msg: &str,
    ) -> Result<(), DomainError> {
        let attempts = job.attempts + 1;
        let is_last = attempts >= job.max_retries;
        let pause = self.save_job_failure(job, is_last).await;
        self.job_repo
            .set_failed(job_id, error_msg, attempts)
            .await?;
        if is_last {
            return self.stop_job(job, error_msg).await;
        }
        self.job_repo.set_status(job_id, JobStatus::Pending).await?;
        self.queue.ack(job_id).await?;
        let delay = pause.map_or_else(
            || Self::get_backoff_secs(attempts),
            |found| found.as_secs_f64(),
        );
        let run_at = get_epoch_now() + delay;
        self.queue.schedule(job_id, run_at, job.priority).await?;
        warn!(
            "job {job_id} failed ({error_msg}), retry {attempts}/{} in {delay}s",
            job.max_retries
        );
        Ok(())
    }

    pub(super) async fn stop_job(&self, job: &Job, error_msg: &str) -> Result<(), DomainError> {
        let job_id = job.id;
        self.job_repo.set_status(job_id, JobStatus::Failed).await?;
        self.queue.move_to_dead(job_id).await?;
        self.metrics.jobs_failed.fetch_add(1, Ordering::Relaxed);
        error!("job {job_id} failed permanently: {error_msg}");
        let outcome = JobOutcome::Failed(error_msg.to_string());
        self.deliver_webhook(job.tenant_id, job_id, outcome).await;
        Ok(())
    }

    async fn save_job_failure(&self, job: &Job, is_last: bool) -> Option<Duration> {
        let saved = self.row_saver.save_failure(job, is_last).await;
        saved.unwrap_or_else(|error| {
            warn!("The failure of job {} did not save: {error}", job.id);
            None
        })
    }

    pub(super) async fn deliver_webhook(&self, tenant_id: Uuid, job_id: Uuid, outcome: JobOutcome) {
        let Ok(Some(tenant)) = self.tenant_repo.find_by_id(tenant_id).await else {
            return;
        };

        if let Some(ref webhook_url) = tenant.webhook_url {
            let wh = self.webhook.clone();
            let url = webhook_url.clone();
            let metrics = self.metrics.clone();
            tokio::spawn(async move {
                wh.deliver(&url, job_id, &outcome).await;
                metrics.webhook_deliveries.fetch_add(1, Ordering::Relaxed);
            });
        }
    }

    pub(super) async fn complete_from_cache(
        &self,
        job_id: Uuid,
        job: &Job,
        cached: &ScrapeJobResult,
    ) -> Result<(), DomainError> {
        if let Err(error) = self.row_saver.save_rows(job, cached).await {
            return self.record_failure(job_id, job, &error.to_string()).await;
        }
        let bytes = cached.html_length as i64;
        self.job_repo
            .set_running(job_id, None, &cached.profile_used)
            .await?;
        self.job_repo.set_completed(job_id, cached).await?;
        self.queue.ack(job_id).await?;
        self.usage_repo.record(job.tenant_id, job_id, bytes).await?;
        self.metrics.cache_hits.fetch_add(1, Ordering::Relaxed);
        self.metrics.record_job_completed(0);
        let outcome = JobOutcome::Completed(cached.clone());
        self.deliver_webhook(job.tenant_id, job_id, outcome).await;
        Ok(())
    }
}

pub(super) fn compute_cache_key(request: &ScrapeJobRequest) -> String {
    let mut hasher = DefaultHasher::new();
    request.extract.hash(&mut hasher);
    request.script.hash(&mut hasher);
    request.wait_for_api.hash(&mut hasher);
    request.screenshot.hash(&mut hasher);
    let hash = hasher.finish();
    if hash == DefaultHasher::new().finish() {
        request.url.clone()
    } else {
        format!("{}#{:x}", request.url, hash)
    }
}

#[cfg(test)]
#[path = "worker_exec_tests.rs"]
mod tests;
