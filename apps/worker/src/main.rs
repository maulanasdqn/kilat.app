mod video_setup;

use std::sync::Arc;

use anyhow::{Context, Result};
use tokio::sync::watch;
use tracing::{info, warn};
use tracing_subscriber::EnvFilter;

use kilat_core::adapter::surreal::{
    SurrealConfig, SurrealInflightLock, SurrealJobRepository, SurrealResponseCache, SurrealStore,
    SurrealTenantRepository, SurrealUsageRepository,
};
use kilat_core::domain::port::{JobQueue, ProfileSelection, ProxySelection, ResponseCache};
use kilat_core::infrastructure::clients::browser::BrowserClient;
use kilat_core::infrastructure::clients::proxy_api::ProxyApiClient;
use kilat_core::infrastructure::dedup::InflightDedup;
use kilat_core::infrastructure::domain_throttle::DomainThrottle;
use kilat_core::infrastructure::intelligence::profile_rotator::ProfileRotator;
use kilat_core::infrastructure::intelligence::proxy_selector::ProxySelector;
use kilat_core::infrastructure::metrics::MetricsCollector;
use kilat_core::infrastructure::queue::amqp_queue::{AmqpConfig, AmqpQueue};
use kilat_core::infrastructure::queue::worker::Worker;
use kilat_core::infrastructure::webhook::WebhookDelivery;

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

#[tokio::main]
async fn main() -> Result<()> {
    init_logging()?;

    let proxy_api_url = env_or("PROXY_API_URL", "http://localhost:3001");
    let proxy_host = env_or("PROXY_HOST", "localhost");
    let proxy_port: u16 = env_or("PROXY_PORT", "1080").parse()?;
    let proxy_pass = required_env("PROXY_PASS")?;
    let browser_url = env_or("BROWSER_URL", "http://localhost:3000");
    let browser_api_key = std::env::var("BROWSER_API_KEY").ok();
    let concurrency: usize = env_or("WORKER_CONCURRENCY", "4").parse()?;
    let cache_ttl: u64 = env_or("CACHE_TTL_SECS", "300").parse()?;
    let domain_max_rpm: u32 = env_or("DOMAIN_MAX_RPM", "30").parse()?;

    let store = SurrealStore::connect(&SurrealConfig::from_env()?)
        .await
        .context("Could not connect to SurrealDB. Check SURREAL_URL and SURREAL_PASS.")?;

    let prefetch = u16::try_from(concurrency).unwrap_or(u16::MAX);
    let queue: Arc<dyn JobQueue> = Arc::new(
        AmqpQueue::connect(AmqpConfig::from_env(prefetch))
            .await
            .context("Could not connect to RabbitMQ. Check AMQP_URL.")?,
    );
    let response_cache: Arc<dyn ResponseCache> =
        Arc::new(SurrealResponseCache::new(store.clone(), cache_ttl));
    let dedup = Arc::new(InflightDedup::new(Arc::new(SurrealInflightLock::new(
        store.clone(),
    ))));
    let domain_throttle = Arc::new(DomainThrottle::new(domain_max_rpm));
    let metrics = Arc::new(MetricsCollector::new());

    let job_repo = Arc::new(SurrealJobRepository::new(store.clone()));
    let tenant_repo = Arc::new(SurrealTenantRepository::new(store.clone()));
    let usage_repo = Arc::new(SurrealUsageRepository::new(store.clone()));
    let webhook = Arc::new(WebhookDelivery::new());

    let proxy_api_client: Arc<ProxyApiClient> = Arc::new(ProxyApiClient::new(&proxy_api_url));
    let browser_client: Arc<BrowserClient> =
        Arc::new(BrowserClient::new(&browser_url, browser_api_key));

    let proxy_selector: Arc<dyn ProxySelection> = Arc::new(ProxySelector::new(
        proxy_api_client,
        proxy_host,
        proxy_port,
        proxy_pass,
    ));
    let profile_rotator: Arc<dyn ProfileSelection> =
        Arc::new(ProfileRotator::new(browser_client.clone()));

    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let video_shutdown_rx = shutdown_rx.clone();
    let video_producer = video_setup::build_video_producer(&store).await?;

    info!("starting worker (concurrency={concurrency}, cache TTL={cache_ttl}s, domain limit={domain_max_rpm} rpm)");

    let worker = Arc::new(Worker::new(
        queue,
        job_repo,
        tenant_repo,
        usage_repo,
        proxy_selector,
        profile_rotator,
        browser_client,
        response_cache,
        dedup,
        domain_throttle,
        metrics.clone(),
        webhook,
        concurrency,
        shutdown_rx,
    ));

    let handle = tokio::spawn(async move { worker.run().await });
    let video_handle = tokio::spawn(async move {
        if let Some(producer) = video_producer {
            producer.run(video_shutdown_rx).await;
        } else {
            warn!("Video production is off. Set OPENROUTER_API_KEY and BYTEPLUS_API_KEY.");
        }
    });

    tokio::signal::ctrl_c().await?;
    info!("shutting down...");
    let _ = shutdown_tx.send(true);
    let _ = handle.await;
    let _ = video_handle.await;

    let snap = metrics.snapshot();
    info!(
        "final metrics — processed: {}, failed: {}, cache hits: {}, dedup coalesced: {}",
        snap.jobs_processed, snap.jobs_failed, snap.cache_hits, snap.dedup_coalesced
    );

    info!("worker stopped");
    Ok(())
}
