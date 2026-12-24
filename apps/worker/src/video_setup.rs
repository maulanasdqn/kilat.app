use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use kilat_core::adapter::media_setup::build_media_store;
use kilat_core::adapter::surreal::{
    SurrealMarketingRepository, SurrealStore, SurrealVideoRepository,
};
use kilat_core::infrastructure::queue::amqp_message::VIDEOS_QUEUE;
use kilat_core::infrastructure::queue::amqp_queue::{AmqpConfig, AmqpQueue};
use kilat_insights::chat::{self, ChatClient, ChatConfig};
use kilat_insights::script_writer::ScriptWriter;
use kilat_video::producer::{ProducerPorts, VideoProducer};
use kilat_video::seedance::{self, SeedanceClient, SeedanceConfig};

use crate::get_env_or;

const VIDEO_PREFETCH: u16 = 1;

fn find_key(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|key| !key.is_empty())
}

async fn connect_video_queue() -> Result<AmqpQueue> {
    let config = AmqpConfig {
        consume_queue: VIDEOS_QUEUE,
        ..AmqpConfig::from_env(VIDEO_PREFETCH)
    };
    AmqpQueue::connect(config)
        .await
        .context("Could not connect to RabbitMQ for videos. Check AMQP_URL.")
}

pub async fn build_video_producer(store: &SurrealStore) -> Result<Option<VideoProducer>> {
    let (Some(chat_key), Some(render_key)) =
        (find_key("OPENROUTER_API_KEY"), find_key("BYTEPLUS_API_KEY"))
    else {
        return Ok(None);
    };
    let chat = ChatClient::new(ChatConfig {
        base_url: get_env_or("OPENROUTER_URL", chat::OPENROUTER_URL),
        api_key: chat_key,
        model: get_env_or("OPENROUTER_MODEL", chat::DEFAULT_MODEL),
    });
    let renderer = SeedanceClient::new(SeedanceConfig {
        base_url: get_env_or("BYTEPLUS_URL", seedance::SEEDANCE_URL),
        api_key: render_key,
        model: get_env_or("BYTEPLUS_MODEL", seedance::DEFAULT_MODEL),
        duration_secs: get_env_or("VIDEO_DURATION_SECS", "8")
            .parse()
            .context("VIDEO_DURATION_SECS must be a number")?,
        resolution: get_env_or("VIDEO_RESOLUTION", "720p"),
    });
    let ports = ProducerPorts {
        videos: Arc::new(SurrealVideoRepository::new(store.clone())),
        queue: Arc::new(connect_video_queue().await?),
        marketing: Arc::new(SurrealMarketingRepository::new(store.clone())),
        writer: Arc::new(ScriptWriter::new(Arc::new(chat))),
        renderer: Arc::new(renderer),
        media: build_media_store()?,
    };
    let check_interval = get_env_or("VIDEO_CHECK_SECS", "5")
        .parse()
        .context("VIDEO_CHECK_SECS must be a number")?;
    Ok(Some(VideoProducer::new(
        ports,
        Duration::from_secs(check_interval),
    )))
}
