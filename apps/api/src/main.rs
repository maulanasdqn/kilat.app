mod marketing_setup;

use std::net::SocketAddr;
use std::sync::Arc;

use anyhow::{Context, Result};
use sqlx::postgres::PgPoolOptions;
use tracing::info;
use tracing_subscriber::EnvFilter;

use kilat_api::http::{self, AppState, ProxyConfig};
use kilat_core::adapter::postgres::{PgJobRepository, PgTenantRepository, PgUsageRepository};
use kilat_core::application::scrape_service::ScrapeServiceImpl;
use kilat_core::domain::port::{JobQueue, ResponseCache};
use kilat_core::infrastructure::cache::RedisResponseCache;
use kilat_core::infrastructure::clients::proxy_api::ProxyApiClient;
use kilat_core::infrastructure::metrics::MetricsCollector;
use kilat_core::infrastructure::queue::redis_queue::RedisQueue;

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

    let database_url = required_env("DATABASE_URL")?;
    let admin_key = required_env("API_ADMIN_KEY")?;
    let redis_url = env_or("REDIS_URL", "redis://localhost:6379");
    let proxy_api_url = env_or("PROXY_API_URL", "http://localhost:3001");
    let proxy_host = env_or("PROXY_HOST", "localhost");
    let proxy_port: u16 = env_or("PROXY_PORT", "1080").parse()?;
    let proxy_pass = required_env("PROXY_PASS")?;
    let listen: SocketAddr = env_or("API_LISTEN", "0.0.0.0:3002").parse()?;
    let cache_ttl: u64 = env_or("CACHE_TTL_SECS", "300").parse()?;

    let pool = PgPoolOptions::new()
        .max_connections(20)
        .connect(&database_url)
        .await
        .context("failed to connect to database")?;

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .context("failed to run migrations")?;

    let queue: Arc<dyn JobQueue> = Arc::new(RedisQueue::new(&redis_url).await?);

    let redis_client =
        redis::Client::open(redis_url.as_str()).context("failed to open redis for cache")?;
    let cache_conn = redis::aio::ConnectionManager::new(redis_client)
        .await
        .context("failed to connect redis for cache")?;
    let response_cache: Arc<dyn ResponseCache> =
        Arc::new(RedisResponseCache::new(cache_conn, cache_ttl));

    let tenant_repo = Arc::new(PgTenantRepository::new(pool.clone()));
    let job_repo = Arc::new(PgJobRepository::new(pool.clone()));
    let usage_repo = Arc::new(PgUsageRepository::new(pool.clone()));
    let carrier_client = Arc::new(ProxyApiClient::new(&proxy_api_url));
    let scrape_service = Arc::new(ScrapeServiceImpl::new(
        job_repo.clone(),
        queue.clone(),
        usage_repo.clone(),
    ));
    let metrics = Arc::new(MetricsCollector::new());

    let state = Arc::new(AppState {
        tenant_repo,
        job_repo,
        usage_repo,
        queue,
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
        marketing: marketing_setup::build_marketing_state(&pool)?,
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
