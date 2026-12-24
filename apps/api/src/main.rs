mod account_setup;
mod marketing_setup;

use std::net::SocketAddr;
use std::sync::Arc;

use anyhow::{Context, Result};
use tracing::info;
use tracing_subscriber::EnvFilter;

use kilat_api::http::{self, AppState, ProxyConfig};
use kilat_core::adapter::surreal::{
    save_missing_types, SurrealConfig, SurrealJobRepository, SurrealResponseCache, SurrealStore,
    SurrealTenantRepository, SurrealUsageRepository,
};
use kilat_core::application::scrape_service::{ScrapePorts, ScrapeServiceImpl};
use kilat_core::domain::port::{JobQueue, RateLimiter, ResponseCache};
use kilat_core::infrastructure::clients::proxy_api::ProxyApiClient;
use kilat_core::infrastructure::memory_rate_limiter::MemoryRateLimiter;
use kilat_core::infrastructure::metrics::MetricsCollector;
use kilat_core::infrastructure::queue::amqp_queue::{AmqpConfig, AmqpQueue};

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

fn required_env(key: &str) -> Result<String> {
    std::env::var(key).with_context(|| format!("{key} must be set"))
}

fn init_logging() -> Result<()> {
    let filter = EnvFilter::from_default_env().add_directive("kilat=info".parse()?);
    let json_logs = env_or("LOG_FORMAT", "text") == "json";

    if json_logs {
        tracing_subscriber::fmt()
            .json()
            .with_env_filter(filter)
            .init();
    } else {
        tracing_subscriber::fmt().with_env_filter(filter).init();
    }
    Ok(())
}

const API_PREFETCH: u16 = 1;

#[tokio::main]
async fn main() -> Result<()> {
    init_logging()?;

    let admin_key = required_env("API_ADMIN_KEY")?;
    let proxy_api_url = env_or("PROXY_API_URL", "http://localhost:3001");
    let proxy_host = env_or("PROXY_HOST", "localhost");
    let proxy_port: u16 = env_or("PROXY_PORT", "1080").parse()?;
    let proxy_pass = required_env("PROXY_PASS")?;
    let listen: SocketAddr = env_or("API_LISTEN", "0.0.0.0:3002").parse()?;
    let cache_ttl: u64 = env_or("CACHE_TTL_SECS", "300").parse()?;

    let store = SurrealStore::connect(&SurrealConfig::from_env()?)
        .await
        .context("Could not connect to SurrealDB. Check SURREAL_URL and SURREAL_PASS.")?;

    let amqp = Arc::new(
        AmqpQueue::connect(AmqpConfig::from_env(API_PREFETCH))
            .await
            .context("Could not connect to RabbitMQ. Check AMQP_URL.")?,
    );
    let queue: Arc<dyn JobQueue> = amqp.clone();
    let response_cache: Arc<dyn ResponseCache> =
        Arc::new(SurrealResponseCache::new(store.clone(), cache_ttl));
    let rate_limiter: Arc<dyn RateLimiter> = Arc::new(MemoryRateLimiter::default());

    let tenant_repo = Arc::new(SurrealTenantRepository::new(store.clone()));
    let job_repo = Arc::new(SurrealJobRepository::new(store.clone()));
    let usage_repo = Arc::new(SurrealUsageRepository::new(store.clone()));
    let carrier_client = Arc::new(ProxyApiClient::new(&proxy_api_url));
    let scrape_service = Arc::new(ScrapeServiceImpl::new(ScrapePorts {
        job_repo: job_repo.clone(),
        queue: queue.clone(),
        usage_repo: usage_repo.clone(),
        rate_limiter: rate_limiter.clone(),
    }));
    let metrics = Arc::new(MetricsCollector::new());

    start_type_check(store.clone());
    let accounts = account_setup::build_account_state(&store, tenant_repo.as_ref()).await?;

    let state = Arc::new(AppState {
        tenant_repo,
        job_repo,
        usage_repo,
        queue,
        rate_limiter,
        carrier_client,
        scrape_service,
        response_cache,
        proxy_config: ProxyConfig {
            proxy_host,
            proxy_port,
            proxy_pass,
        },
        admin_key,
        metrics,
        marketing: marketing_setup::build_marketing_state(&store, amqp)?,
        accounts,
    });

    let app = http::router(state);
    let listener = tokio::net::TcpListener::bind(listen).await?;

    info!("kilat-api listening on {listen}");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    info!("kilat-api shut down cleanly");
    Ok(())
}

fn start_type_check(store: SurrealStore) {
    tokio::spawn(async move {
        match save_missing_types(&store).await {
            Ok(saved) => info!(saved, "Saved the product types of old ads."),
            Err(err) => tracing::warn!(error = %err, "Did not save the product types of old ads."),
        }
    });
}

async fn shutdown_signal() {
    let ctrl_c = tokio::signal::ctrl_c();

    #[cfg(unix)]
    {
        let mut sigterm = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler");
        tokio::select! {
            _ = ctrl_c => info!("received SIGINT, starting graceful shutdown"),
            _ = sigterm.recv() => info!("received SIGTERM, starting graceful shutdown"),
        }
    }

    #[cfg(not(unix))]
    {
        ctrl_c.await.ok();
        info!("received SIGINT, starting graceful shutdown");
    }
}
