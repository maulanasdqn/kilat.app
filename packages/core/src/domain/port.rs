use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::entity::{
    CacheStats, CarrierDetails, Job, QueueStats, RateLimitDetails, ScrapeJobRequest,
    ScrapeJobResult, Tenant, TenantPlan, UsageRecord,
};
use super::error::DomainError;
use super::job_options::{JobOptions, JobQuery};
use super::job_status::JobStatus;

pub type Result<T> = std::result::Result<T, DomainError>;

#[async_trait]
pub trait TenantRepository: Send + Sync {
    async fn find_by_api_key(&self, key: &str) -> Result<Option<Tenant>>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Tenant>>;
    async fn create(&self, email: &str, plan: TenantPlan) -> Result<Tenant>;
    async fn list(&self, limit: i64, offset: i64) -> Result<Vec<Tenant>>;
    async fn update_plan(&self, id: Uuid, plan: TenantPlan) -> Result<()>;
    async fn set_active(&self, id: Uuid, active: bool) -> Result<()>;
    async fn set_webhook_url(&self, id: Uuid, url: Option<&str>) -> Result<()>;
    async fn set_limits(&self, id: Uuid, rate_limit_rpm: i32, concurrent_limit: i32) -> Result<()>;
    async fn regenerate_api_key(&self, id: Uuid) -> Result<String>;
}

#[async_trait]
pub trait JobRepository: Send + Sync {
    async fn create(
        &self,
        tenant_id: Uuid,
        request: &ScrapeJobRequest,
        options: &JobOptions,
    ) -> Result<Job>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Job>>;
    async fn list_by_tenant(&self, tenant_id: Uuid, query: &JobQuery) -> Result<Vec<Job>>;
    async fn set_running(
        &self,
        id: Uuid,
        carrier_id: Option<Uuid>,
        profile_name: &str,
    ) -> Result<()>;
    async fn set_completed(&self, id: Uuid, result: &ScrapeJobResult) -> Result<()>;
    async fn set_failed(&self, id: Uuid, error: &str, attempts: i32) -> Result<()>;
    async fn set_status(&self, id: Uuid, status: JobStatus) -> Result<()>;
    async fn count_running_for_tenant(&self, tenant_id: Uuid) -> Result<i64>;
    async fn count_by_tenant(&self, tenant_id: Uuid, status: Option<JobStatus>) -> Result<i64>;
    async fn update_priority(&self, id: Uuid, priority: i16) -> Result<()>;
    async fn delete(&self, id: Uuid) -> Result<()>;
    async fn delete_completed_before(&self, before: DateTime<Utc>) -> Result<u64>;
    async fn list_all(&self, tenant_id: Option<Uuid>, query: &JobQuery) -> Result<Vec<Job>>;
    async fn count_all(&self, status: Option<JobStatus>, tenant_id: Option<Uuid>) -> Result<i64>;
}

#[async_trait]
pub trait JobRowSaver: Send + Sync {
    async fn save_rows(&self, job: &Job, result: &ScrapeJobResult) -> Result<()>;
    async fn save_failure(&self, job: &Job, is_last: bool) -> Result<Option<Duration>>;
}

#[async_trait]
pub trait UsageRepository: Send + Sync {
    async fn record(&self, tenant_id: Uuid, job_id: Uuid, bytes: i64) -> Result<()>;
    async fn load_usage_total(&self, tenant_id: Uuid, since: DateTime<Utc>) -> Result<i64>;
    async fn count_for_tenant(&self, tenant_id: Uuid, since: DateTime<Utc>) -> Result<i64>;
    async fn list_for_tenant(
        &self,
        tenant_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<UsageRecord>>;
}

#[async_trait]
pub trait CarrierSource: Send + Sync {
    async fn list_carriers(&self) -> Result<Vec<CarrierDetails>>;
}

#[async_trait]
pub trait Scraper: Send + Sync {
    async fn scrape(
        &self,
        profile: &str,
        request: &ScrapeJobRequest,
        proxy_url: Option<&str>,
    ) -> Result<ScrapeJobResult>;
    async fn list_profiles(&self) -> Result<Vec<String>>;
}

#[async_trait]
pub trait ProxySelection: Send + Sync {
    async fn select_proxy(&self, request: &ScrapeJobRequest) -> Result<Option<String>>;
    async fn report_proxy_failure(&self, proxy_url: &str);
}

#[async_trait]
pub trait ProfileSelection: Send + Sync {
    async fn select_profile(&self, request: &ScrapeJobRequest) -> Result<String>;
    async fn report_profile_failure(&self, profile: &str);
}

#[async_trait]
pub trait ScrapeService: Send + Sync {
    async fn validate_request(&self, tenant: &Tenant) -> Result<()>;

    async fn submit_job(
        &self,
        tenant: &Tenant,
        request: &ScrapeJobRequest,
        options: &JobOptions,
    ) -> Result<Job>;

    async fn get_job(&self, tenant_id: Uuid, job_id: Uuid) -> Result<Job>;

    async fn list_jobs(&self, tenant_id: Uuid, query: &JobQuery) -> Result<Vec<Job>>;

    async fn cancel_job(&self, tenant_id: Uuid, job_id: Uuid) -> Result<()>;
    async fn retry_job(&self, tenant_id: Uuid, job_id: Uuid) -> Result<Job>;
    async fn update_priority(&self, tenant_id: Uuid, job_id: Uuid, priority: i16) -> Result<()>;
}

#[async_trait]
pub trait JobQueue: Send + Sync {
    async fn enqueue(&self, job_id: Uuid, priority: i16) -> Result<()>;
    async fn schedule(&self, job_id: Uuid, run_at_epoch: f64, priority: i16) -> Result<()>;
    async fn dequeue(&self, timeout_secs: f64) -> Result<Option<Uuid>>;
    async fn ack(&self, job_id: Uuid) -> Result<()>;
    async fn move_to_dead(&self, job_id: Uuid) -> Result<()>;
    async fn queue_stats(&self) -> Result<QueueStats>;
    async fn retry_dead(&self, limit: usize) -> Result<u64>;
}

#[async_trait]
pub trait RateLimiter: Send + Sync {
    async fn try_take_rate_limit(&self, tenant_id: &Uuid, limit_rpm: i32) -> Result<bool>;
    async fn get_rate_limit(&self, tenant_id: &Uuid, limit_rpm: i32) -> Result<RateLimitDetails>;
}

#[async_trait]
pub trait InflightLock: Send + Sync {
    async fn try_acquire(&self, key: &str, job_id: Uuid) -> Result<bool>;
    async fn release(&self, key: &str, job_id: Uuid) -> Result<()>;
    async fn is_held(&self, key: &str) -> Result<bool>;
}

#[async_trait]
pub trait ResponseCache: Send + Sync {
    async fn get(&self, url: &str) -> Result<Option<ScrapeJobResult>>;
    async fn set(&self, url: &str, result: &ScrapeJobResult, ttl_secs: Option<u64>) -> Result<()>;
    async fn flush(&self) -> Result<u64>;
    async fn stats(&self) -> Result<CacheStats>;
    async fn delete_expired(&self) -> Result<u64>;
}
