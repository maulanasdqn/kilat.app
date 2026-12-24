use std::sync::Arc;

use anyhow::{Context, Result};
use kilat_core::adapter::media_setup::build_media_store;
use kilat_core::adapter::surreal::{
    SurrealBrandRepository, SurrealFolderRepository, SurrealMarketingRepository,
    SurrealSearchRepository, SurrealShopRepository, SurrealStore, SurrealVideoRepository,
};
use kilat_core::application::image_mirror::ImageMirror;
use kilat_core::domain::brand_voice::BrandReader;
use kilat_core::domain::marketing_port::{TechniqueAnalysis, VideoQueue};
use kilat_insights::chat::{ChatApi, ChatConfig, DEFAULT_MODEL, OPENROUTER_URL};
use kilat_insights::technique_analyzer::TechniqueAnalyzer;
use kilat_insights::voice_reader::VoiceReader;

use kilat_api::http::marketing::boards::BoardState;
use kilat_api::http::marketing::brand_voice::BrandState;
use kilat_api::http::marketing::MarketingState;

use crate::get_env_or;

fn build_chat() -> Option<Arc<ChatApi>> {
    let api_key = std::env::var("OPENROUTER_API_KEY")
        .ok()
        .filter(|key| !key.is_empty())?;
    Some(Arc::new(ChatApi::new(ChatConfig {
        base_url: get_env_or("OPENROUTER_URL", OPENROUTER_URL),
        api_key,
        model: get_env_or("OPENROUTER_MODEL", DEFAULT_MODEL),
    })))
}

fn build_analysis(chat: Arc<ChatApi>) -> Arc<dyn TechniqueAnalysis> {
    Arc::new(TechniqueAnalyzer::new(chat))
}

fn build_reader(chat: Arc<ChatApi>) -> Arc<dyn BrandReader> {
    Arc::new(VoiceReader::new(chat))
}

fn build_brand_state(store: &SurrealStore, chat: Option<Arc<ChatApi>>) -> Result<BrandState> {
    let monthly_reads = get_env_or("BRAND_READ_MONTHLY_LIMIT", "1000")
        .parse()
        .context("BRAND_READ_MONTHLY_LIMIT must be a number")?;
    Ok(BrandState {
        reader: chat.map(build_reader),
        searches: Arc::new(SurrealSearchRepository::new(store.clone())),
        monthly_reads,
    })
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
    let chat = build_chat();
    Ok(MarketingState {
        repository: repository.clone(),
        shops: Arc::new(SurrealShopRepository::new(store.clone())),
        brands: Arc::new(SurrealBrandRepository::new(store.clone())),
        boards: BoardState::build(&folders, is_share_open),
        videos: Arc::new(SurrealVideoRepository::new(store.clone())),
        video_queue,
        analysis: chat.clone().map(build_analysis),
        brand_state: build_brand_state(store, chat)?,
        media: media.clone(),
        images: Arc::new(ImageMirror::new(media, repository.clone())),
        daily_video_limit,
    })
}
