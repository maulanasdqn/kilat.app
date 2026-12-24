use std::time::Duration;

use async_trait::async_trait;
use uuid::Uuid;

use super::amqp_message::{JobMessage, VIDEOS_QUEUE};
use super::amqp_queue::{AmqpQueue, NextMessage};
use crate::domain::error::DomainError;
use crate::domain::marketing_port::VideoQueue;
use crate::domain::port::Result;
use crate::domain::video::VideoTicket;

const VIDEO_PRIORITY: u8 = 0;

#[async_trait]
impl VideoQueue for AmqpQueue {
    async fn enqueue_video(&self, video_id: Uuid) -> Result<()> {
        let message = JobMessage {
            job_id: video_id,
            run_at: None,
        };
        self.publish(VIDEOS_QUEUE, message, VIDEO_PRIORITY).await?;
        Ok(())
    }

    async fn dequeue_video(&self, timeout: Duration) -> Result<Option<VideoTicket>> {
        let Some(NextMessage {
            message,
            acker,
            is_redelivered,
            ..
        }) = self.fetch_next_message(timeout).await?
        else {
            return Ok(None);
        };
        self.lock_deliveries().insert(message.job_id, acker);
        Ok(Some(VideoTicket {
            video_id: message.job_id,
            is_redelivered,
        }))
    }

    async fn ack_video(&self, video_id: Uuid) -> Result<()> {
        let acker = self.lock_deliveries().remove(&video_id);
        let Some(acker) = acker else {
            return Err(DomainError::NotFound(format!(
                "No open delivery for video {video_id}. The RabbitMQ link closed, so RabbitMQ sends it again."
            )));
        };
        Self::ack_delivery(&acker).await?;
        Ok(())
    }
}
