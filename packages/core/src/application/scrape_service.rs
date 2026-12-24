use std::sync::Arc;

use async_trait::async_trait;
use chrono::{Datelike, Utc};
use uuid::Uuid;

use crate::domain::entity::{Job, ScrapeJobRequest, Tenant};
use crate::domain::error::DomainError;
use crate::domain::job_options::{JobOptions, JobQuery};
use crate::domain::job_status::JobStatus;
use crate::domain::port::{JobQueue, JobRepository, RateLimiter, ScrapeService, UsageRepository};
use crate::domain::validation::validate_scrape_url;

pub struct QueuedScrapeService {
    job_repo: Arc<dyn JobRepository>,
    queue: Arc<dyn JobQueue>,
    usage_repo: Arc<dyn UsageRepository>,
    rate_limiter: Arc<dyn RateLimiter>,
}

pub struct ScrapePorts {
    pub job_repo: Arc<dyn JobRepository>,
    pub queue: Arc<dyn JobQueue>,
    pub usage_repo: Arc<dyn UsageRepository>,
    pub rate_limiter: Arc<dyn RateLimiter>,
}

impl QueuedScrapeService {
    pub fn new(ports: ScrapePorts) -> Self {
        Self {
            job_repo: ports.job_repo,
            queue: ports.queue,
            usage_repo: ports.usage_repo,
            rate_limiter: ports.rate_limiter,
        }
    }

    async fn enqueue(&self, job: &Job, priority: i16) -> Result<(), DomainError> {
        if let Some(scheduled_at) = job.scheduled_at {
            self.queue
                .schedule(job.id, scheduled_at.timestamp() as f64, priority)
                .await?;
        } else {
            self.queue.enqueue(job.id, priority).await?;
        }
        Ok(())
    }

    async fn validate_quota(&self, tenant: &Tenant) -> Result<(), DomainError> {
        let Some(limit) = tenant.plan.monthly_request_limit() else {
            return Ok(());
        };

        let now = Utc::now();
        let naive = now.date_naive();
        let first_of_month =
            chrono::NaiveDate::from_ymd_opt(naive.year(), naive.month(), 1).unwrap_or(naive);
        let period_start = first_of_month.and_hms_opt(0, 0, 0).unwrap().and_utc();

        let used = self
            .usage_repo
            .count_for_tenant(tenant.id, period_start)
            .await?;

        if used >= limit {
            return Err(DomainError::QuotaExceeded(format!(
                "{:?} plan allows {limit} requests/month",
                tenant.plan
            )));
        }
        Ok(())
    }
}

#[async_trait]
impl ScrapeService for QueuedScrapeService {
    async fn validate_request(&self, tenant: &Tenant) -> Result<(), DomainError> {
        self.validate_quota(tenant).await?;
        let allowed = self
            .rate_limiter
            .try_take_rate_limit(&tenant.id, tenant.rate_limit_rpm)
            .await?;
        if !allowed {
            return Err(DomainError::RateLimitExceeded);
        }
        Ok(())
    }

    async fn submit_job(
        &self,
        tenant: &Tenant,
        request: &ScrapeJobRequest,
        options: &JobOptions,
    ) -> Result<Job, DomainError> {
        validate_scrape_url(&request.url)?;
        self.validate_request(tenant).await?;

        let running = self.job_repo.count_running_for_tenant(tenant.id).await?;
        if running >= i64::from(tenant.concurrent_limit) {
            return Err(DomainError::ConcurrencyLimitExceeded);
        }

        let job = self.job_repo.create(tenant.id, request, options).await?;

        self.enqueue(&job, options.priority).await?;
        Ok(job)
    }

    async fn get_job(&self, tenant_id: Uuid, job_id: Uuid) -> Result<Job, DomainError> {
        let job = self
            .job_repo
            .find_by_id(job_id)
            .await?
            .ok_or_else(|| DomainError::NotFound("job not found".into()))?;

        if job.tenant_id != tenant_id {
            return Err(DomainError::NotFound("job not found".into()));
        }

        Ok(job)
    }

    async fn list_jobs(&self, tenant_id: Uuid, query: &JobQuery) -> Result<Vec<Job>, DomainError> {
        self.job_repo.list_by_tenant(tenant_id, query).await
    }

    async fn cancel_job(&self, tenant_id: Uuid, job_id: Uuid) -> Result<(), DomainError> {
        let job = self.get_job(tenant_id, job_id).await?;
        if job.status != JobStatus::Pending && job.status != JobStatus::Scheduled {
            return Err(DomainError::InvalidInput(
                "can only cancel pending or scheduled jobs".into(),
            ));
        }
        self.job_repo.delete(job_id).await
    }

    async fn retry_job(&self, tenant_id: Uuid, job_id: Uuid) -> Result<Job, DomainError> {
        let job = self.get_job(tenant_id, job_id).await?;
        if job.status != JobStatus::Failed && job.status != JobStatus::Dead {
            return Err(DomainError::InvalidInput(
                "can only retry failed or dead jobs".into(),
            ));
        }

        self.job_repo.set_failed(job_id, "", 0).await?;
        self.job_repo.set_status(job_id, JobStatus::Pending).await?;
        self.queue.enqueue(job_id, job.priority).await?;

        self.job_repo
            .find_by_id(job_id)
            .await?
            .ok_or_else(|| DomainError::NotFound("job not found".into()))
    }

    async fn update_priority(
        &self,
        tenant_id: Uuid,
        job_id: Uuid,
        priority: i16,
    ) -> Result<(), DomainError> {
        let job = self.get_job(tenant_id, job_id).await?;
        if job.status != JobStatus::Pending && job.status != JobStatus::Scheduled {
            return Err(DomainError::InvalidInput(
                "can only reprioritize pending or scheduled jobs".into(),
            ));
        }
        self.job_repo.update_priority(job_id, priority).await
    }
}
