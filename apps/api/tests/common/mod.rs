pub mod account_world;
pub mod mock_job_repo;
pub mod mock_services;
pub mod mocks;

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use axum::body::Body;
use axum::Router;
use chrono::Utc;
use http_body_util::BodyExt;
use uuid::Uuid;

use kilat_api::http::accounts::AccountState;
use kilat_api::http::marketing::boards::BoardState;
use kilat_api::http::marketing::brand_voice::BrandState;
use kilat_api::http::marketing::MarketingState;
use kilat_api::http::{build_router, AppState, ProxyConfig};
use kilat_core::adapter::memory::{
    MemoryBrandRepository, MemoryFolderRepository, MemoryMailer, MemoryMarketingRepository,
    MemoryMediaStore, MemorySearchRepository, MemoryShopRepository, MemoryVideoQueue,
    MemoryVideoRepository,
};
use kilat_core::application::image_mirror::ImageMirror;
use kilat_core::domain::entity::{QueueStats, RateLimitDetails, Tenant, TenantPlan};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::marketing::{Ad, TechniqueDraft};
use kilat_core::domain::marketing_port::TechniqueAnalysis;
use kilat_core::domain::port::{JobQueue, RateLimiter};
use kilat_core::infrastructure::metrics::MetricsCollector;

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
    async fn schedule(&self, _: Uuid, _: f64) -> Result<(), DomainError> {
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

pub struct MockAnalysis;

#[async_trait]
impl TechniqueAnalysis for MockAnalysis {
    async fn analyze_ad(&self, ad: &Ad) -> Result<TechniqueDraft, DomainError> {
        Ok(TechniqueDraft {
            hook: ad.details.title.clone(),
            offer: "offer".into(),
            call_to_action: "buy".into(),
            format: "demo".into(),
            emotion: "joy".into(),
            summary: "summary".into(),
        })
    }
}

pub fn build_marketing_state() -> MarketingState {
    let repository = Arc::new(MemoryMarketingRepository::default());
    let media: Arc<MemoryMediaStore> = Arc::new(MemoryMediaStore::default());
    MarketingState {
        repository: repository.clone(),
        shops: Arc::new(MemoryShopRepository::default()),
        brands: Arc::new(MemoryBrandRepository::default()),
        brand_state: BrandState {
            reader: None,
            searches: Arc::new(MemorySearchRepository::default()),
            monthly_reads: 2,
        },
        boards: BoardState::build(&Arc::new(MemoryFolderRepository::default()), true),
        videos: Arc::new(MemoryVideoRepository::default()),
        video_queue: Arc::new(MemoryVideoQueue::default()),
        analysis: Some(Arc::new(MockAnalysis)),
        media: media.clone(),
        images: Arc::new(ImageMirror::new(media, repository)),
        daily_video_limit: 1,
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
    build_job_app(MockJobRepository::new(), (tenant_repo, marketing, accounts))
}

pub fn build_job_app(
    job_repo: MockJobRepository,
    (tenant_repo, marketing, accounts): (Arc<MockTenantRepository>, MarketingState, AccountState),
) -> Router {
    let job_repo = Arc::new(job_repo);
    let queue = Arc::new(MockJobQueue::new());
    let service = Arc::new(MockScrapeService {
        job_repo: job_repo.clone(),
        queue: queue.clone(),
    });
    let state = Arc::new(AppState {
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
    });
    build_router(state)
}

pub async fn read_json_body(body: Body) -> serde_json::Value {
    let bytes = body.collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}
