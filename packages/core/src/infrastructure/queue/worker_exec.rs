use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::atomic::Ordering;
use std::time::Duration;
use tracing::{error, warn};
use uuid::Uuid;

use crate::domain::entity::{Job, ScrapeJobRequest, ScrapeJobResult};
use crate::domain::error::DomainError;
use crate::domain::job_status::JobStatus;

use super::worker::Worker;

pub(super) const JOB_TIMEOUT: Duration = Duration::from_secs(75);

impl Worker {
    pub(super) fn backoff_delay_secs(attempts: i32) -> f64 {
        match attempts {
            0 => 5.0,
            1 => 30.0,
            2 => 120.0,
            _ => 300.0,
        }
    }

    pub(super) async fn handle_failure(
        &self,
        job_id: Uuid,
        job: &Job,
        error_msg: &str,
    ) -> Result<(), DomainError> {
        let attempts = job.attempts + 1;
        if attempts < job.max_retries {
            self.job_repo
                .set_failed(job_id, error_msg, attempts)
                .await?;
            self.job_repo.set_status(job_id, JobStatus::Pending).await?;
            self.queue.ack(job_id).await?;

            let delay = Self::backoff_delay_secs(attempts);
            let run_at = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs_f64()
                + delay;
            self.queue.schedule(job_id, run_at).await?;

            warn!(
                "job {job_id} failed ({error_msg}), retry {attempts}/{} in {delay}s",
                job.max_retries
            );
        } else {
            self.job_repo
                .set_failed(job_id, error_msg, attempts)
                .await?;
            self.job_repo.set_status(job_id, JobStatus::Failed).await?;
            self.queue.move_to_dead(job_id).await?;
            self.metrics.jobs_failed.fetch_add(1, Ordering::Relaxed);
            error!("job {job_id} failed permanently: {error_msg}");

            self.deliver_webhook(job.tenant_id, job_id, None, Some(error_msg))
                .await;
        }
        Ok(())
    }

    pub(super) async fn deliver_webhook(
        &self,
        tenant_id: Uuid,
        job_id: Uuid,
        result: Option<&ScrapeJobResult>,
        error: Option<&str>,
    ) {
        let Ok(Some(tenant)) = self.tenant_repo.find_by_id(tenant_id).await else {
            return;
        };

        if let Some(ref webhook_url) = tenant.webhook_url {
            let wh = self.webhook.clone();
            let url = webhook_url.clone();
            let result_owned = result.cloned();
            let error_owned = error.map(String::from);
            let metrics = self.metrics.clone();
            tokio::spawn(async move {
                wh.deliver(&url, job_id, result_owned.as_ref(), error_owned.as_deref())
                    .await;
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
        let bytes = cached.html_length as i64;
        self.job_repo
            .set_running(job_id, None, &cached.profile_used)
            .await?;
        self.job_repo.set_completed(job_id, cached).await?;
        self.queue.ack(job_id).await?;
        self.usage_repo.record(job.tenant_id, job_id, bytes).await?;
        self.metrics.cache_hits.fetch_add(1, Ordering::Relaxed);
        self.metrics.record_job_completed(0);
        self.deliver_webhook(job.tenant_id, job_id, Some(cached), None)
            .await;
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
