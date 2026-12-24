mod account_setup;
mod app_setup;
mod marketing_setup;

use std::net::SocketAddr;
use std::sync::Arc;

use anyhow::{Context, Result};
use tracing::info;
use tracing_subscriber::EnvFilter;

use kilat_api::http;
use kilat_core::adapter::surreal::{
    save_missing_types, save_stale_cards, SurrealConfig, SurrealStore,
};
use kilat_core::infrastructure::queue::amqp_queue::{AmqpConfig, AmqpQueue};

use app_setup::{build_app_state, ApiSettings};

fn get_env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

fn get_required_env(key: &str) -> Result<String> {
    std::env::var(key).with_context(|| format!("{key} must be set"))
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

const API_PREFETCH: u16 = 1;

#[tokio::main]
async fn main() -> Result<()> {
    start_logging()?;
    let settings = ApiSettings::from_env()?;
    let listen: SocketAddr = get_env_or("API_LISTEN", "0.0.0.0:3002").parse()?;
    let store = SurrealStore::connect(&SurrealConfig::from_env()?)
        .await
        .context("Could not connect to SurrealDB. Check SURREAL_URL and SURREAL_PASS.")?;
    let amqp = Arc::new(
        AmqpQueue::connect(AmqpConfig::from_env(API_PREFETCH))
            .await
            .context("Could not connect to RabbitMQ. Check AMQP_URL.")?,
    );
    save_old_cards(&store).await;
    start_type_check(store.clone());
    let state = build_app_state(&store, amqp, settings).await?;
    let app = http::build_router(state);
    let listener = tokio::net::TcpListener::bind(listen).await?;
    info!("kilat-api listening on {listen}");
    axum::serve(listener, app)
        .with_graceful_shutdown(wait_for_shutdown())
        .await?;
    info!("kilat-api shut down cleanly");
    Ok(())
}

async fn save_old_cards(store: &SurrealStore) {
    match save_stale_cards(store).await {
        Ok(saved) => info!(saved, "The cards of all ads are ready."),
        Err(err) => tracing::warn!(error = %err, "Did not save the cards of old ads."),
    }
}

fn start_type_check(store: SurrealStore) {
    tokio::spawn(async move {
        match save_missing_types(&store).await {
            Ok(saved) => info!(saved, "Saved the product types of old ads."),
            Err(err) => tracing::warn!(error = %err, "Did not save the product types of old ads."),
        }
    });
}

async fn wait_for_shutdown() {
    let interrupt = tokio::signal::ctrl_c();

    #[cfg(unix)]
    {
        let mut sigterm = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler");
        tokio::select! {
            _ = interrupt => info!("received SIGINT, starting graceful shutdown"),
            _ = sigterm.recv() => info!("received SIGTERM, starting graceful shutdown"),
        }
    }

    #[cfg(not(unix))]
    {
        interrupt.await.ok();
        info!("received SIGINT, starting graceful shutdown");
    }
}
