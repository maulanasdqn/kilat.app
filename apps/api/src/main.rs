mod account_setup;
mod app_setup;
mod blog_setup;
mod discord_setup;
mod marketing_setup;
mod plan_setup;
mod question_setup;

use std::net::SocketAddr;
use std::sync::Arc;

use anyhow::{Context, Result};
use tracing::info;
use tracing_subscriber::EnvFilter;

use kilat_api::http::discord::run_old_requests;
use kilat_api::http::launch::run_launch_mails;
use kilat_api::http::marketing::ask_letters::run_open_mails;
use kilat_api::http::marketing::boards::lost_ads::run_lost_ads;
use kilat_api::http::marketing::late_bills::run_late_mails;
use kilat_api::http::marketing::plan_turns::run_plan_turns;
use kilat_api::http::marketing::post_letters::run_daily_mails;
use kilat_api::http::marketing::questions::looks::run_question_looks;
use kilat_api::http::marketing::trial_mails::run_trial_mails;
use kilat_api::http::marketing::video_news::run_video_mails;
use kilat_api::http::marketing::weekly::turns::run_weekly_posts;
use kilat_api::http::projects::work_mails::run_work_mails;
use kilat_api::http::{self, AppState};
use kilat_core::adapter::surreal::{
    save_missing_texts, save_missing_types, save_stale_cards, SurrealConfig, SurrealStore,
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

fn start_turns(state: &Arc<AppState>) {
    let turns = state.clone();
    tokio::spawn(async move { run_plan_turns(&turns).await });
    let bills = state.clone();
    tokio::spawn(async move { run_late_mails(&bills).await });
    let trials = state.clone();
    tokio::spawn(async move { run_trial_mails(&trials).await });
    let asks = state.clone();
    tokio::spawn(async move { run_open_mails(&asks).await });
    let videos = state.clone();
    tokio::spawn(async move { run_video_mails(&videos).await });
    let mails = state.clone();
    tokio::spawn(async move { run_daily_mails(&mails).await });
    let work = state.clone();
    tokio::spawn(async move { run_work_mails(&work).await });
    let launches = state.clone();
    tokio::spawn(async move { run_launch_mails(&launches).await });
    let weekly = state.clone();
    tokio::spawn(async move { run_weekly_posts(&weekly).await });
    let lost = state.clone();
    tokio::spawn(async move { run_lost_ads(&lost).await });
    let discord = state.clone();
    tokio::spawn(async move { run_old_requests(&discord).await });
    let questions = state.clone();
    tokio::spawn(async move { run_question_looks(&questions).await });
}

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
    if let Err(error) = update_old_rows(&store).await {
        tracing::warn!(%error, "Did not update the old rows. Read the SurrealDB log.");
    }
    let state = build_app_state(&store, amqp, settings).await?;
    start_turns(&state);
    let app = http::build_router(state);
    let listener = tokio::net::TcpListener::bind(listen).await?;
    info!("kilat-api listening on {listen}");
    axum::serve(listener, app)
        .with_graceful_shutdown(wait_for_shutdown())
        .await?;
    info!("kilat-api shut down cleanly");
    Ok(())
}

async fn update_old_rows(store: &SurrealStore) -> Result<()> {
    let ads = save_missing_types(store).await?;
    let texts = save_missing_texts(store).await?;
    let cards = save_stale_cards(store).await?;
    info!(ads, texts, cards, "The old rows are ready.");
    Ok(())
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
