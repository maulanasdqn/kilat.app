use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use kilat_core::adapter::media_setup::build_media_store;
use kilat_core::adapter::surreal::{
    SurrealBrandRepository, SurrealCustomerRepository, SurrealFolderRepository,
    SurrealMarketingRepository, SurrealPostRepository, SurrealSceneRepository,
    SurrealSearchRepository, SurrealShopRepository, SurrealStore, SurrealVideoRepository,
};
use kilat_core::adapter::web_picture::WebPictures;
use kilat_core::application::image_mirror::ImageMirror;
use kilat_core::application::post_service::PostService;
use kilat_core::application::small_pictures::SmallPictures;
use kilat_core::domain::brand_voice::BrandReader;
use kilat_core::domain::marketing_port::{TechniqueAnalysis, VideoQueue};
use kilat_core::domain::source_switch::SourceSwitch;
use kilat_insights::chat::{ChatApi, ChatConfig, DEFAULT_MODEL, OPENROUTER_URL};
use kilat_insights::post_writer::PostWriter;
use kilat_insights::technique_analyzer::TechniqueAnalyzer;
use kilat_insights::voice_reader::VoiceReader;

use kilat_api::http::marketing::boards::BoardState;
use kilat_api::http::marketing::brand_voice::BrandState;
use kilat_api::http::marketing::post_setup::PostSetup;
use kilat_api::http::marketing::post_videos::VideoSetup;
use kilat_api::http::marketing::MarketingState;

use crate::blog_setup::{build_blog_state, build_open_web};
use crate::get_env_or;
use crate::plan_setup::{build_credit_setup, find_article_price, find_email_price};
use crate::question_setup::build_question_setup;

const PRICE_TIMEOUT: Duration = Duration::from_secs(25);
const BATCH_WAIT: Duration = Duration::from_secs(10);

fn build_chat(store: &SurrealStore) -> Option<Arc<ChatApi>> {
    let api_key = std::env::var("OPENROUTER_API_KEY")
        .ok()
        .filter(|key| !key.is_empty())?;
    Some(Arc::new(ChatApi::new(
        ChatConfig {
            base_url: get_env_or("OPENROUTER_URL", OPENROUTER_URL),
            api_key,
            model: get_env_or("OPENROUTER_MODEL", DEFAULT_MODEL),
        },
        Arc::new(SurrealCustomerRepository::new(store.clone())),
    )))
}

fn build_analysis(chat: Arc<ChatApi>) -> Arc<dyn TechniqueAnalysis> {
    Arc::new(TechniqueAnalyzer::new(chat))
}

fn build_reader(chat: Arc<ChatApi>) -> Arc<dyn BrandReader> {
    Arc::new(VoiceReader::new(chat))
}

fn build_post_setup(store: &SurrealStore, chat: Option<Arc<ChatApi>>) -> Result<PostSetup> {
    let read_number = |name: &'static str, start: &str| {
        let number = get_env_or(name, start).parse::<i64>();
        number.with_context(|| format!("{name} must be a number"))
    };
    let is_open: bool = get_env_or("POST_WRITER_OPEN", "false")
        .parse()
        .context("POST_WRITER_OPEN must be true or false")?;
    let posts = Arc::new(SurrealPostRepository::new(store.clone()));
    let service = chat.filter(|_| is_open).map(|chat| {
        let writer = Arc::new(PostWriter::new(chat));
        Arc::new(PostService::new(posts, writer))
    });
    Ok(PostSetup {
        service,
        monthly_total: read_number("POST_MONTHLY_LIMIT", "1000")?,
        monthly_posts: read_number("POST_WORKSPACE_LIMIT", "100")?,
        has_articles: find_article_price()?.is_some(),
        email_price: find_email_price()?,
        max_changes: read_number("POST_CHANGE_LIMIT", "10")?,
        price_timeout: PRICE_TIMEOUT,
        batch_wait: BATCH_WAIT,
    })
}

fn build_video_setup(store: &SurrealStore) -> Result<VideoSetup> {
    let is_open = get_env_or("VIDEO_MAKER_OPEN", "false").parse();
    let daily_files = get_env_or("VIDEO_FILE_DAILY_LIMIT", "20").parse();
    let monthly_files = get_env_or("VIDEO_FILE_MONTHLY_LIMIT", "200").parse();
    let scenes = Arc::new(SurrealSceneRepository::new(store.clone()));
    Ok(VideoSetup {
        scenes: scenes.clone(),
        files: scenes,
        daily_files: daily_files.context("VIDEO_FILE_DAILY_LIMIT must be a number")?,
        monthly_files: monthly_files.context("VIDEO_FILE_MONTHLY_LIMIT must be a number")?,
        is_open: is_open.context("VIDEO_MAKER_OPEN must be true or false")?,
    })
}

fn build_brand_state(store: &SurrealStore, chat: Option<Arc<ChatApi>>) -> Result<BrandState> {
    let monthly_reads = get_env_or("BRAND_READ_MONTHLY_LIMIT", "1000")
        .parse()
        .context("BRAND_READ_MONTHLY_LIMIT must be a number")?;
    Ok(BrandState {
        reader: chat.map(build_reader),
        searches: Arc::new(SurrealSearchRepository::new(store.clone())),
        switch: SourceSwitch::parse(&get_env_or("CLOSED_SOURCES", ""))
            .context("CLOSED_SOURCES has a wrong name")?,
        monthly_reads,
        site_pictures: Arc::new(WebPictures::new(build_open_web()?)),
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
    let chat = build_chat(store);
    Ok(MarketingState {
        repository: repository.clone(),
        shops: Arc::new(SurrealShopRepository::new(store.clone())),
        brands: Arc::new(SurrealBrandRepository::new(store.clone())),
        boards: BoardState::build(&folders, is_share_open),
        videos: Arc::new(SurrealVideoRepository::new(store.clone())),
        video_queue,
        analysis: chat.clone().map(build_analysis),
        brand_state: build_brand_state(store, chat.clone())?,
        questions: build_question_setup(store, chat.clone())?,
        posts: build_post_setup(store, chat)?,
        post_videos: build_video_setup(store)?,
        blog: build_blog_state(store, &media)?,
        credits: build_credit_setup(store)?,
        media: media.clone(),
        pictures: Arc::new(SmallPictures::new(media.clone())),
        images: Arc::new(ImageMirror::new(media, repository.clone())),
        daily_video_limit,
    })
}
