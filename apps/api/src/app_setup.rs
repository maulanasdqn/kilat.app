use std::sync::Arc;

use anyhow::{Context, Result};

use kilat_api::http::{AppState, ProxyConfig};
use kilat_core::adapter::surreal::{
    SurrealJobRepository, SurrealResponseCache, SurrealStore, SurrealTenantRepository,
    SurrealUsageRepository,
};
use kilat_core::application::scrape_service::{QueuedScrapeService, ScrapePorts};
use kilat_core::domain::port::{JobQueue, RateLimiter, ResponseCache};
use kilat_core::infrastructure::clients::proxy_api::ProxyApi;
use kilat_core::infrastructure::memory_rate_limiter::MemoryRateLimiter;
use kilat_core::infrastructure::metrics::MetricsCollector;
use kilat_core::infrastructure::queue::amqp_queue::AmqpQueue;

use crate::account_setup::build_account_state;
use crate::marketing_setup::build_marketing_state;
use crate::{get_env_or, get_required_env};

pub struct ApiSettings {
    pub admin_key: String,
    pub proxy_api_url: String,
    pub proxy_config: ProxyConfig,
    pub cache_ttl: u64,
}

impl ApiSettings {
    pub fn from_env() -> Result<Self> {
        Ok(Self {
            admin_key: get_required_env("API_ADMIN_KEY")?,
            proxy_api_url: get_env_or("PROXY_API_URL", "http://localhost:3001"),
            proxy_config: ProxyConfig {
                proxy_host: get_env_or("PROXY_HOST", "localhost"),
                proxy_port: get_env_or("PROXY_PORT", "1080")
                    .parse()
                    .context("PROXY_PORT must be a port number")?,
                proxy_pass: get_required_env("PROXY_PASS")?,
            },
            cache_ttl: get_env_or("CACHE_TTL_SECS", "300")
                .parse()
                .context("CACHE_TTL_SECS must be a number of seconds")?,
        })
    }
}

pub async fn build_app_state(
    store: &SurrealStore,
    amqp: Arc<AmqpQueue>,
    settings: ApiSettings,
) -> Result<Arc<AppState>> {
    let queue: Arc<dyn JobQueue> = amqp.clone();
    let rate_limiter: Arc<dyn RateLimiter> = Arc::new(MemoryRateLimiter::default());
    let job_repo = Arc::new(SurrealJobRepository::new(store.clone()));
    let usage_repo = Arc::new(SurrealUsageRepository::new(store.clone()));
    let scrape_service = Arc::new(QueuedScrapeService::new(ScrapePorts {
        job_repo: job_repo.clone(),
        queue: queue.clone(),
        usage_repo: usage_repo.clone(),
        rate_limiter: rate_limiter.clone(),
    }));
    let response_cache: Arc<dyn ResponseCache> =
        Arc::new(SurrealResponseCache::new(store.clone(), settings.cache_ttl));
    let tenant_repo = Arc::new(SurrealTenantRepository::new(store.clone()));
    let accounts = build_account_state(store, tenant_repo.as_ref()).await?;
    Ok(Arc::new(AppState {
        tenant_repo,
        job_repo,
        usage_repo,
        queue,
        rate_limiter,
        carrier_client: Arc::new(ProxyApi::new(&settings.proxy_api_url)),
        scrape_service,
        response_cache,
        proxy_config: settings.proxy_config,
        admin_key: settings.admin_key,
        metrics: Arc::new(MetricsCollector::new()),
        marketing: build_marketing_state(store, amqp)?,
        accounts,
    }))
}
