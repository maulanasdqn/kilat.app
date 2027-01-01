pub mod account_world;
pub mod added_world;
pub mod credit_world;
pub mod discord_world;
pub mod email_world;
pub mod fake_email;
pub mod fake_writer;
pub mod job_world;
pub mod marketing_world;
pub mod mock_job_repo;
pub mod mock_services;
pub mod mocks;
pub mod post_world;
pub mod project_world;
pub mod question_world;
pub mod stripe_world;
pub mod weekly_world;
pub mod yes_world;

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use axum::body::Body;
use axum::Router;
use chrono::Utc;
use http_body_util::BodyExt;
use uuid::Uuid;

use kilat_api::http::accounts::AccountState;
use kilat_api::http::marketing::MarketingState;
use kilat_api::http::{build_router, AppState, ProxyConfig};
use kilat_core::adapter::memory::MemoryMailer;
use kilat_core::domain::entity::{QueueStats, RateLimitDetails, Tenant, TenantPlan};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::port::{JobQueue, RateLimiter};
use kilat_core::infrastructure::metrics::MetricsCollector;

pub use marketing_world::build_marketing_state;
pub use mock_job_repo::MockJobRepository;
pub use mock_services::{MockCarrierApi, MockResponseCache, MockScrapeService};
pub use mocks::{MockTenantRepository, MockUsageRepository};

pub struct MockJobQueue {
    pub enqueued: Mutex<Vec<Uuid>>,
}

impl MockJobQueue {
    pub fn new() -> Self {
        Self {
            enqueued: Mutex::new(Vec::new()),
        }
    }
}

#[async_trait]
impl RateLimiter for MockJobQueue {
    async fn try_take_rate_limit(&self, _: &Uuid, _: i32) -> Result<bool, DomainError> {
        Ok(true)
    }
    async fn get_rate_limit(
        &self,
        _: &Uuid,
        limit_rpm: i32,
    ) -> Result<RateLimitDetails, DomainError> {
        Ok(RateLimitDetails {
            limit: limit_rpm,
            remaining: i64::from(limit_rpm),
            reset_epoch: 0,
        })
    }
}

#[async_trait]
impl JobQueue for MockJobQueue {
    async fn enqueue(&self, job_id: Uuid, _priority: i16) -> Result<(), DomainError> {
        self.enqueued.lock().unwrap().push(job_id);
        Ok(())
    }
    async fn schedule(&self, _: Uuid, _: f64, _: i16) -> Result<(), DomainError> {
        Ok(())
    }
    async fn dequeue(&self, _: f64) -> Result<Option<Uuid>, DomainError> {
        Ok(None)
    }
    async fn ack(&self, _: Uuid) -> Result<(), DomainError> {
        Ok(())
    }
    async fn move_to_dead(&self, _: Uuid) -> Result<(), DomainError> {
        Ok(())
    }
    async fn queue_stats(&self) -> Result<QueueStats, DomainError> {
        Ok(QueueStats {
            pending: 0,
            pending_high: 0,
            pending_default: 0,
            pending_low: 0,
            processing: 0,
            scheduled: 0,
            dead: 0,
        })
    }
    async fn retry_dead(&self, _: usize) -> Result<u64, DomainError> {
        Ok(0)
    }
}

pub fn test_tenant() -> Tenant {
    Tenant {
        id: Uuid::new_v4(),
        email: "user@test.com".into(),
        api_key: "sk_test_key_123".into(),
        plan: TenantPlan::Pro,
        active: true,
        rate_limit_rpm: 60,
        concurrent_limit: 5,
        webhook_url: None,
        created_at: Utc::now(),
    }
}

pub fn test_app() -> Router {
    test_app_with_tenant_repo(Arc::new(MockTenantRepository::new()))
}

pub fn test_app_with_tenant(tenant: Tenant) -> Router {
    test_app_with_tenant_repo(Arc::new(MockTenantRepository::with_tenant(tenant)))
}

pub fn test_app_with_tenant_repo(tenant_repo: Arc<MockTenantRepository>) -> Router {
    let mailer = Arc::new(MemoryMailer::default());
    let accounts = account_world::build_accounts(mailer, None);
    build_app(tenant_repo, build_marketing_state(), accounts)
}

pub fn build_app(
    tenant_repo: Arc<MockTenantRepository>,
    marketing: MarketingState,
    accounts: AccountState,
) -> Router {
    let jobs = Arc::new(MockJobRepository::new());
    build_job_app(jobs, (tenant_repo, marketing, accounts))
}

pub fn build_job_app(
    job_repo: Arc<MockJobRepository>,
    (tenant_repo, marketing, accounts): (Arc<MockTenantRepository>, MarketingState, AccountState),
) -> Router {
    build_router(build_job_state(
        job_repo,
        (tenant_repo, marketing, accounts),
    ))
}

pub fn build_job_state(
    job_repo: Arc<MockJobRepository>,
    (tenant_repo, marketing, accounts): (Arc<MockTenantRepository>, MarketingState, AccountState),
) -> Arc<AppState> {
    let queue = Arc::new(MockJobQueue::new());
    let service = Arc::new(MockScrapeService {
        job_repo: job_repo.clone(),
        queue: queue.clone(),
    });
    Arc::new(AppState {
        tenant_repo,
        job_repo,
        usage_repo: Arc::new(MockUsageRepository),
        queue: queue.clone(),
        rate_limiter: queue,
        carrier_client: Arc::new(MockCarrierApi),
        scrape_service: service,
        response_cache: Arc::new(MockResponseCache),
        proxy_config: ProxyConfig {
            proxy_host: "localhost".into(),
            proxy_port: 1080,
            proxy_pass: "test_pass".into(),
        },
        admin_key: "admin_test_key".into(),
        metrics: Arc::new(MetricsCollector::new()),
        marketing,
        accounts,
    })
}

pub async fn read_json_body(body: Body) -> serde_json::Value {
    let bytes = body.collect().await.unwrap().to_bytes();
    read_answer(&bytes).unwrap()
}

pub fn read_answer(bytes: &[u8]) -> serde_json::Result<serde_json::Value> {
    let answer: serde_json::Value = serde_json::from_slice(bytes)?;
    let length = answer.to_string().len();
    assert_eq!(length, bytes.len(), "The answer has a field two times.");
    Ok(answer)
}
