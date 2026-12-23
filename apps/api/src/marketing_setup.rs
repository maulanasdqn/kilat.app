use std::sync::Arc;

use anyhow::{Context, Result};
use kilat_core::adapter::surreal::{
    SurrealFolderRepository, SurrealMarketingRepository, SurrealShopRepository, SurrealStore,
    SurrealVideoRepository,
};
use kilat_core::domain::marketing_port::TechniqueAnalysis;
use kilat_insights::chat::{ChatClient, ChatConfig, DEFAULT_MODEL, OPENROUTER_URL};
use kilat_insights::technique_analyzer::TechniqueAnalyzer;

use kilat_api::http::marketing::MarketingState;

use crate::env_or;

fn build_analysis() -> Option<Arc<dyn TechniqueAnalysis>> {
    let api_key = std::env::var("OPENROUTER_API_KEY")
        .ok()
        .filter(|key| !key.is_empty())?;
    let chat = ChatClient::new(ChatConfig {
        base_url: env_or("OPENROUTER_URL", OPENROUTER_URL),
        api_key,
        model: env_or("OPENROUTER_MODEL", DEFAULT_MODEL),
    });
    Some(Arc::new(TechniqueAnalyzer::new(Arc::new(chat))))
}

pub fn build_marketing_state(store: &SurrealStore) -> Result<MarketingState> {
    let daily_video_limit = env_or("VIDEO_DAILY_LIMIT", "10")
        .parse()
        .context("VIDEO_DAILY_LIMIT must be a number")?;
    Ok(MarketingState {
        repository: Arc::new(SurrealMarketingRepository::new(store.clone())),
        shops: Arc::new(SurrealShopRepository::new(store.clone())),
        folders: Arc::new(SurrealFolderRepository::new(store.clone())),
        videos: Arc::new(SurrealVideoRepository::new(store.clone())),
        analysis: build_analysis(),
        video_dir: env_or("VIDEO_DIR", "./videos").into(),
        daily_video_limit,
    })
}
