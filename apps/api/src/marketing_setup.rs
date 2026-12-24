use std::sync::Arc;

use anyhow::{Context, Result};
use kilat_core::adapter::media_setup::build_media_store;
use kilat_core::adapter::surreal::{
    SurrealBrandRepository, SurrealFolderRepository, SurrealMarketingRepository,
    SurrealShopRepository, SurrealStore, SurrealVideoRepository,
};
use kilat_core::application::image_mirror::ImageMirror;
use kilat_core::domain::marketing_port::{TechniqueAnalysis, VideoQueue};
use kilat_insights::chat::{ChatApi, ChatConfig, DEFAULT_MODEL, OPENROUTER_URL};
use kilat_insights::technique_analyzer::TechniqueAnalyzer;

use kilat_api::http::marketing::boards::BoardState;
use kilat_api::http::marketing::MarketingState;

use crate::get_env_or;

fn build_analysis() -> Option<Arc<dyn TechniqueAnalysis>> {
    let api_key = std::env::var("OPENROUTER_API_KEY")
        .ok()
        .filter(|key| !key.is_empty())?;
    let chat = ChatApi::new(ChatConfig {
        base_url: get_env_or("OPENROUTER_URL", OPENROUTER_URL),
        api_key,
        model: get_env_or("OPENROUTER_MODEL", DEFAULT_MODEL),
    });
    Some(Arc::new(TechniqueAnalyzer::new(Arc::new(chat))))
}

pub fn build_marketing_state(
    store: &SurrealStore,
    video_queue: Arc<dyn VideoQueue>,
) -> Result<MarketingState> {
    let daily_video_limit = get_env_or("VIDEO_DAILY_LIMIT", "10")
        .parse()
        .context("VIDEO_DAILY_LIMIT must be a number")?;
    let repository = Arc::new(SurrealMarketingRepository::new(store.clone()));
    let folders = Arc::new(SurrealFolderRepository::new(store.clone()));
    let is_share_open = get_env_or("SHARE_OPEN", "false")
        .parse()
        .context("SHARE_OPEN must be true or false")?;
    let media = build_media_store()?;
    Ok(MarketingState {
        repository: repository.clone(),
        shops: Arc::new(SurrealShopRepository::new(store.clone())),
        brands: Arc::new(SurrealBrandRepository::new(store.clone())),
        boards: BoardState::build(&folders, is_share_open),
        videos: Arc::new(SurrealVideoRepository::new(store.clone())),
        video_queue,
        analysis: build_analysis(),
        media: media.clone(),
        images: Arc::new(ImageMirror::new(media, repository.clone())),
        daily_video_limit,
    })
}
