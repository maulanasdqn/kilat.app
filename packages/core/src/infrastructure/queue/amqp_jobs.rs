use std::time::Duration;

use async_trait::async_trait;
use lapin::options::BasicGetOptions;
use lapin::types::ShortString;
use uuid::Uuid;

use super::amqp_message::{
    build_delay_queue, find_delay_seconds, get_epoch_now, read_body, to_priority, JobMessage,
    DEAD_QUEUE, JOBS_QUEUE,
};
use super::amqp_queue::{AmqpQueue, NextMessage};
use super::amqp_topology::map_amqp_error;
use crate::domain::entity::QueueStats;
use crate::domain::error::DomainError;
use crate::domain::port::JobQueue;

const DEFAULT_PRIORITY: i16 = 5;
const EARLY_MARGIN_SECS: f64 = 1.0;

impl AmqpQueue {
    async fn publish_delayed(
        &self,
        job_id: Uuid,
        run_at: f64,
        priority: u8,
    ) -> Result<(), DomainError> {
        let delay = run_at - get_epoch_now();
        let message = JobMessage {
            job_id,
            run_at: Some(run_at),
        };
        if delay <= 0.0 {
            return self.publish(JOBS_QUEUE, message, priority).await;
        }
        let queue = build_delay_queue(find_delay_seconds(delay));
        self.publish(&queue, message, priority).await
    }

    fn take_acker(&self, job_id: Uuid) -> Option<lapin::Acker> {
        self.lock_deliveries().remove(&job_id)
    }
}

#[async_trait]
impl JobQueue for AmqpQueue {
    async fn enqueue(&self, job_id: Uuid, priority: i16) -> Result<(), DomainError> {
        let message = JobMessage {
            job_id,
            run_at: None,
        };
        self.publish(JOBS_QUEUE, message, to_priority(priority))
            .await
    }

    async fn schedule(
        &self,
        job_id: Uuid,
        run_at_epoch: f64,
        priority: i16,
    ) -> Result<(), DomainError> {
        self.publish_delayed(job_id, run_at_epoch, to_priority(priority))
            .await
    }

    async fn dequeue(&self, timeout_secs: f64) -> Result<Option<Uuid>, DomainError> {
        let timeout = Duration::from_secs_f64(timeout_secs.max(0.0));
        let Some(NextMessage {
            message,
            acker,
            priority,
            ..
        }) = self.fetch_next_message(timeout).await?
        else {
            return Ok(None);
        };
        if let Some(run_at) = message
            .run_at
            .filter(|run_at| *run_at > get_epoch_now() + EARLY_MARGIN_SECS)
        {
            self.publish_delayed(message.job_id, run_at, priority)
                .await?;
            Self::ack_delivery(&acker).await?;
            return Ok(None);
        }
        self.lock_deliveries().insert(message.job_id, acker);
        Ok(Some(message.job_id))
    }

    async fn ack(&self, job_id: Uuid) -> Result<(), DomainError> {
        match self.take_acker(job_id) {
            Some(acker) => Self::ack_delivery(&acker).await,
            None => Ok(()),
        }
    }

    async fn move_to_dead(&self, job_id: Uuid) -> Result<(), DomainError> {
        self.publish(
            DEAD_QUEUE,
            JobMessage {
                job_id,
                run_at: None,
            },
            0,
        )
        .await?;
        self.ack(job_id).await
    }

    async fn queue_stats(&self) -> Result<QueueStats, DomainError> {
        match &self.api {
            Some(api) => api.fetch_stats().await,
            None => self.load_counts().await,
        }
    }

    async fn retry_dead(&self, limit: usize) -> Result<u64, DomainError> {
        let channel = self.get_channel().await?;
        let mut retried = 0;
        for _ in 0..limit {
            let found = channel
                .basic_get(ShortString::from(DEAD_QUEUE), BasicGetOptions::default())
                .await
                .map_err(map_amqp_error)?;
            let Some(message) = found else {
                break;
            };
            if let Some(job) = read_body(&message.delivery.data) {
                self.enqueue(job.job_id, DEFAULT_PRIORITY).await?;
            }
            Self::ack_delivery(&message.delivery.acker).await?;
            retried += 1;
        }
        Ok(retried)
    }
}
