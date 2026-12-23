use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use kilat_core::adapter::media_setup::build_media_store;
use kilat_core::adapter::surreal::{
    SurrealMarketingRepository, SurrealStore, SurrealVideoRepository,
};
use kilat_insights::chat::{self, ChatClient, ChatConfig};
use kilat_insights::script_writer::ScriptWriter;
use kilat_video::producer::{ProducerPorts, VideoProducer};
use kilat_video::seedance::{self, SeedanceClient, SeedanceConfig};

use crate::env_or;

fn find_key(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|key| !key.is_empty())
}

pub fn build_video_producer(store: &SurrealStore) -> Result<Option<VideoProducer>> {
    let (Some(chat_key), Some(render_key)) =
        (find_key("OPENROUTER_API_KEY"), find_key("BYTEPLUS_API_KEY"))
    else {
        return Ok(None);
    };
    let chat = ChatClient::new(ChatConfig {
        base_url: env_or("OPENROUTER_URL", chat::OPENROUTER_URL),
        api_key: chat_key,
        model: env_or("OPENROUTER_MODEL", chat::DEFAULT_MODEL),
    });
    let renderer = SeedanceClient::new(SeedanceConfig {
        base_url: env_or("BYTEPLUS_URL", seedance::SEEDANCE_URL),
        api_key: render_key,
        model: env_or("BYTEPLUS_MODEL", seedance::DEFAULT_MODEL),
        duration_secs: env_or("VIDEO_DURATION_SECS", "8")
            .parse()
            .context("VIDEO_DURATION_SECS must be a number")?,
        resolution: env_or("VIDEO_RESOLUTION", "720p"),
    });
    let ports = ProducerPorts {
        videos: Arc::new(SurrealVideoRepository::new(store.clone())),
        marketing: Arc::new(SurrealMarketingRepository::new(store.clone())),
        writer: Arc::new(ScriptWriter::new(Arc::new(chat))),
        renderer: Arc::new(renderer),
        media: build_media_store()?,
    };
    let check_interval = env_or("VIDEO_CHECK_SECS", "5")
        .parse()
        .context("VIDEO_CHECK_SECS must be a number")?;
    Ok(Some(VideoProducer::new(
        ports,
        Duration::from_secs(check_interval),
    )))
}
