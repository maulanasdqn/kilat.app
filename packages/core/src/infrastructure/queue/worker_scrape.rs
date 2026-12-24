use std::sync::atomic::Ordering;
use tracing::{info, warn};
use uuid::Uuid;

use crate::domain::entity::{Job, ScrapeJobRequest, ScrapeJobResult};
use crate::domain::error::DomainError;
use crate::infrastructure::content_validator;
use crate::infrastructure::webhook::JobOutcome;

use super::worker::Worker;
use super::worker_exec::{compute_cache_key, JOB_TIMEOUT};

struct ScrapeAttempt<'a> {
    job_id: Uuid,
    job: &'a Job,
    cache_key: String,
    proxy_url: Option<String>,
    profile: String,
}

impl Worker {
    pub(super) async fn run_scrape(
        &self,
        job_id: Uuid,
        job: &Job,
        request: &ScrapeJobRequest,
    ) -> Result<(), DomainError> {
        let cache_key = compute_cache_key(request);
        let (proxy_url, profile) = match self.select_route(request).await {
            Ok(route) => route,
            Err(error) => {
                let _ = self.dedup.release(&cache_key, job_id).await;
                return self.record_failure(job_id, job, &error.to_string()).await;
            }
        };
        let attempt = ScrapeAttempt {
            job_id,
            job,
            cache_key,
            proxy_url,
            profile,
        };
        self.job_repo
            .set_running(job_id, None, &attempt.profile)
            .await?;
        let outcome = self.fetch_with_timeout(&attempt, request).await;
        self.save_scrape_outcome(&attempt, outcome).await
    }

    async fn select_route(
        &self,
        request: &ScrapeJobRequest,
    ) -> Result<(Option<String>, String), DomainError> {
        let proxy_url = self.proxy_selector.select_proxy(request).await?;
        let profile = self.profile_rotator.select_profile(request).await?;
        Ok((proxy_url, profile))
    }

    async fn fetch_with_timeout(
        &self,
        attempt: &ScrapeAttempt<'_>,
        request: &ScrapeJobRequest,
    ) -> Result<ScrapeJobResult, DomainError> {
        let scrape =
            self.scrape_client
                .scrape(&attempt.profile, request, attempt.proxy_url.as_deref());
        if let Ok(inner) = tokio::time::timeout(JOB_TIMEOUT, scrape).await {
            return inner;
        }
        let job_id = attempt.job_id;
        let timeout_secs = JOB_TIMEOUT.as_secs();
        self.metrics.jobs_timed_out.fetch_add(1, Ordering::Relaxed);
        warn!("job {job_id} timed out after {timeout_secs}s");
        let _ = self.dedup.release(&attempt.cache_key, attempt.job_id).await;
        Err(DomainError::Upstream(format!(
            "job timed out after {timeout_secs}s"
        )))
    }

    async fn save_scrape_outcome(
        &self,
        attempt: &ScrapeAttempt<'_>,
        outcome: Result<ScrapeJobResult, DomainError>,
    ) -> Result<(), DomainError> {
        let (job_id, job) = (attempt.job_id, attempt.job);
        match outcome {
            Ok(result) => {
                let validation = content_validator::validate(&result);
                if validation.is_valid {
                    return self.on_scrape_success(attempt, &result).await;
                }
                let reason = validation.reason.unwrap_or_default();
                warn!("job {job_id} soft-blocked: {reason}");
                self.reject_blocked_scrape(attempt, &format!("soft block: {reason}"))
                    .await
            }
            Err(DomainError::ScrapeBlocked) => {
                self.reject_blocked_scrape(attempt, "blocked by target site")
                    .await
            }
            Err(e) => {
                let _ = self.dedup.release(&attempt.cache_key, attempt.job_id).await;
                self.record_failure(job_id, job, &e.to_string()).await?;
                Ok(())
            }
        }
    }

    async fn reject_blocked_scrape(
        &self,
        attempt: &ScrapeAttempt<'_>,
        reason: &str,
    ) -> Result<(), DomainError> {
        let _ = self.dedup.release(&attempt.cache_key, attempt.job_id).await;
        if let Some(proxy) = &attempt.proxy_url {
            self.proxy_selector.report_proxy_failure(proxy).await;
        }
        self.profile_rotator
            .report_profile_failure(&attempt.profile)
            .await;
        self.record_failure(attempt.job_id, attempt.job, reason)
            .await?;
        Ok(())
    }

    async fn on_scrape_success(
        &self,
        attempt: &ScrapeAttempt<'_>,
        result: &ScrapeJobResult,
    ) -> Result<(), DomainError> {
        let (job_id, job) = (attempt.job_id, attempt.job);
        let cache_key = attempt.cache_key.as_str();
        if let Err(error) = self.row_saver.save_rows(job, result).await {
            let _ = self.dedup.release(cache_key, job_id).await;
            return self.record_failure(job_id, job, &error.to_string()).await;
        }
        let bytes = result.html_length as i64;
        self.job_repo.set_completed(job_id, result).await?;
        self.queue.ack(job_id).await?;
        self.usage_repo.record(job.tenant_id, job_id, bytes).await?;
        self.metrics.record_job_completed(result.elapsed_ms);
        info!("job {job_id} completed in {}ms", result.elapsed_ms);

        if let Err(e) = self.response_cache.set(cache_key, result, None).await {
            warn!("failed to cache result for {cache_key}: {e}");
        }
        let _ = self.dedup.release(cache_key, job_id).await;

        let outcome = JobOutcome::Completed(result.clone());
        self.deliver_webhook(job.tenant_id, job_id, outcome).await;
        Ok(())
    }
}
