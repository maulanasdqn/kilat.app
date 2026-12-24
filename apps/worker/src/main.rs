mod video_setup;
mod worker_settings;
mod worker_setup;

use anyhow::{Context, Result};
use tokio::signal::unix::{signal, SignalKind};
use tokio::sync::watch;
use tracing::{info, warn};
use tracing_subscriber::EnvFilter;

use kilat_core::adapter::surreal::{SurrealConfig, SurrealStore};
use kilat_core::infrastructure::metrics::MetricsCollector;

use worker_settings::WorkerSettings;

fn get_env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

fn start_logging() -> Result<()> {
    let filter = EnvFilter::from_default_env().add_directive("kilat=info".parse()?);
    let json_logs = get_env_or("LOG_FORMAT", "text") == "json";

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

fn log_final_metrics(metrics: &MetricsCollector) {
    let snap = metrics.snapshot();
    info!(
        "final metrics — processed: {}, failed: {}, cache hits: {}, dedup coalesced: {}",
        snap.jobs_processed, snap.jobs_failed, snap.cache_hits, snap.dedup_coalesced
    );
}

async fn wait_for_stop() -> Result<()> {
    let mut terminate = signal(SignalKind::terminate())?;
    tokio::select! {
        result = tokio::signal::ctrl_c() => result?,
        _ = terminate.recv() => {}
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    start_logging()?;
    let settings = WorkerSettings::from_env()?;
    let store = SurrealStore::connect(&SurrealConfig::from_env()?)
        .await
        .context("Could not connect to SurrealDB. Check SURREAL_URL and SURREAL_PASS.")?;
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let video_shutdown_rx = shutdown_rx.clone();
    let maker_shutdown_rx = shutdown_rx.clone();
    let scene_maker = video_setup::build_scene_maker(&store).await?;
    let video_producer = video_setup::build_video_producer(&store).await?;
    let (worker, metrics) = worker_setup::build_worker(&store, &settings, shutdown_rx).await?;
    info!(
        "starting worker (concurrency={}, cache TTL={}s, domain limit={} rpm)",
        settings.concurrency, settings.cache_ttl, settings.domain_max_rpm
    );
    let handle = tokio::spawn(async move { worker.run().await });
    let video_handle = tokio::spawn(async move {
        if let Some(producer) = video_producer {
            producer.run(video_shutdown_rx).await;
        } else {
            warn!("Video production is off. Set OPENROUTER_API_KEY and BYTEPLUS_API_KEY.");
        }
    });
    let maker_handle = tokio::spawn(async move {
        if let Some(maker) = scene_maker {
            maker.run(maker_shutdown_rx).await;
        } else {
            warn!("The videos of posts are off. Install ffmpeg.");
        }
    });
    wait_for_stop().await?;
    info!("shutting down...");
    let _ = shutdown_tx.send(true);
    let _ = handle.await;
    let _ = video_handle.await;
    let _ = maker_handle.await;
    log_final_metrics(&metrics);
    info!("worker stopped");
    Ok(())
}
