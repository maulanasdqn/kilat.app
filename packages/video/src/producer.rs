use std::sync::Arc;
use std::time::Duration;

use kilat_core::domain::error::DomainError;
use kilat_core::domain::marketing::{Product, Technique};
use kilat_core::domain::marketing_port::{
    MarketingRepository, ScriptWriting, VideoQueue, VideoRendering, VideoRepository,
};
use kilat_core::domain::media::{build_video_key, MediaObject};
use kilat_core::domain::media_port::MediaStore;
use kilat_core::domain::port::Result;
use kilat_core::domain::video::{RenderRequest, RenderState, Video, VideoScript, VideoTicket};
use tokio::sync::watch;
use tracing::{error, info, warn};

const MAX_STATE_CHECKS: u32 = 120;
const MAX_CHECK_ERRORS: u32 = 5;
const VIDEO_TYPE: &str = "video/mp4";
const QUEUE_WAIT: Duration = Duration::from_secs(5);

pub struct ProducerPorts {
    pub videos: Arc<dyn VideoRepository>,
    pub queue: Arc<dyn VideoQueue>,
    pub marketing: Arc<dyn MarketingRepository>,
    pub writer: Arc<dyn ScriptWriting>,
    pub renderer: Arc<dyn VideoRendering>,
    pub media: Arc<dyn MediaStore>,
}

pub struct VideoProducer {
    ports: ProducerPorts,
    check_interval: Duration,
}

impl VideoProducer {
    pub fn new(ports: ProducerPorts, check_interval: Duration) -> Self {
        Self {
            ports,
            check_interval,
        }
    }

    pub async fn run(&self, mut shutdown: watch::Receiver<bool>) {
        match self.requeue_pending().await {
            Ok(count) => info!("Queued {count} pending videos again."),
            Err(err) => error!("Failed to queue the pending videos again: {err}"),
        }
        loop {
            tokio::select! {
                _ = shutdown.changed() => return,
                () = self.run_cycle() => {}
            }
        }
    }

    pub async fn requeue_pending(&self) -> Result<usize> {
        let pending_ids = self.ports.videos.load_pending_ids().await?;
        for video_id in &pending_ids {
            self.ports.queue.enqueue_video(*video_id).await?;
        }
        Ok(pending_ids.len())
    }

    async fn run_cycle(&self) {
        if let Err(err) = self.produce_next().await {
            error!("Failed to take a video from the queue: {err}");
            tokio::time::sleep(self.check_interval).await;
        }
    }

    pub async fn produce_next(&self) -> Result<bool> {
        let Some(ticket) = self.ports.queue.dequeue_video(QUEUE_WAIT).await? else {
            return Ok(false);
        };
        self.produce_ticket(&ticket).await?;
        self.ports.queue.ack_video(ticket.video_id).await?;
        Ok(true)
    }

    async fn produce_ticket(&self, ticket: &VideoTicket) -> Result<()> {
        let Some(video) = self.ports.videos.claim(ticket).await? else {
            info!(
                "Skipped video {}, because it is not pending.",
                ticket.video_id
            );
            return Ok(());
        };
        match self.produce(&video).await {
            Ok(file_name) => {
                self.ports
                    .videos
                    .set_completed(video.id, &file_name)
                    .await?;
                info!("Completed video {}.", video.id);
            }
            Err(err) => {
                self.ports
                    .videos
                    .set_failed(video.id, &err.to_string())
                    .await?;
                warn!("Failed video {}: {err}", video.id);
            }
        }
        Ok(())
    }

    async fn produce(&self, video: &Video) -> Result<String> {
        let task_id = match &video.render_task_id {
            Some(task_id) => task_id.clone(),
            None => self.start_render(video).await?,
        };
        let video_url = self.wait_for_render(&task_id).await?;
        let bytes = self.ports.renderer.fetch_file(&video_url).await?;
        self.save_file(video, &bytes).await
    }

    async fn start_render(&self, video: &Video) -> Result<String> {
        let (product, technique) = self.load_inputs(video).await?;
        let script = self.ports.writer.write_script(&product, &technique).await?;
        self.ports.videos.save_script(video.id, &script).await?;
        let request = RenderRequest {
            prompt: build_prompt(&script),
            image_url: product.details.image_url,
        };
        let task_id = self.ports.renderer.submit(&request).await?;
        self.ports
            .videos
            .save_render_task(video.id, &task_id)
            .await?;
        Ok(task_id)
    }

    async fn load_inputs(&self, video: &Video) -> Result<(Product, Technique)> {
        let marketing = &self.ports.marketing;
        let product = marketing
            .find_product(video.tenant_id, video.product_id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("product {}", video.product_id)))?;
        let technique = marketing
            .find_technique(video.tenant_id, video.technique_id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("technique {}", video.technique_id)))?;
        Ok((product, technique))
    }

    async fn wait_for_render(&self, task_id: &str) -> Result<String> {
        let mut error_count = 0;
        for _ in 0..MAX_STATE_CHECKS {
            match self.ports.renderer.fetch_state(task_id).await {
                Ok(RenderState::Succeeded { video_url }) => return Ok(video_url),
                Ok(RenderState::Failed { reason }) => return Err(DomainError::Upstream(reason)),
                Ok(RenderState::Running) => error_count = 0,
                Err(err) if error_count >= MAX_CHECK_ERRORS => return Err(err),
                Err(_) => error_count += 1,
            }
            tokio::time::sleep(self.check_interval).await;
        }
        Err(DomainError::Upstream(format!(
            "render task {task_id} did not finish in time"
        )))
    }

    async fn save_file(&self, video: &Video, bytes: &[u8]) -> Result<String> {
        let file_name = format!("{}.mp4", video.id);
        let object = MediaObject {
            bytes: bytes.to_vec(),
            content_type: VIDEO_TYPE.to_string(),
        };
        self.ports
            .media
            .save_object(&build_video_key(&file_name), &object)
            .await?;
        Ok(file_name)
    }
}

fn build_prompt(script: &VideoScript) -> String {
    format!(
        "{} A narrator says in Indonesian: \"{}\"",
        script.scene, script.narration
    )
}
