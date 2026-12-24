use std::collections::HashMap;
use std::sync::Mutex as StdMutex;
use std::time::Duration;

use futures_util::StreamExt;
use lapin::options::{BasicAckOptions, BasicConsumeOptions, BasicNackOptions, BasicPublishOptions};
use lapin::types::{FieldTable, ShortString};
use lapin::{Acker, BasicProperties, Channel, Connection, Consumer};
use tokio::sync::Mutex;
use uuid::Uuid;

use super::amqp_message::{build_body, read_body, JobMessage, JOBS_QUEUE};
use super::amqp_stats::QueueApi;
use super::amqp_topology::{map_amqp_error, open_channel};
use crate::domain::error::DomainError;

const PERSISTENT_DELIVERY: u8 = 2;
const CONSUMER_TAG: &str = "kilat-worker";

pub struct AmqpConfig {
    pub url: String,
    pub api_url: Option<String>,
    pub prefetch: u16,
    pub consume_queue: &'static str,
}

pub struct NextMessage {
    pub message: JobMessage,
    pub acker: Acker,
    pub priority: u8,
    pub is_redelivered: bool,
}

const DEFAULT_AMQP_URL: &str = "amqp://guest:guest@localhost:5672/%2f";

impl AmqpConfig {
    pub fn from_env(prefetch: u16) -> Self {
        let read = |name: &str| {
            std::env::var(name)
                .ok()
                .filter(|value| !value.trim().is_empty())
        };
        Self {
            url: read("AMQP_URL").unwrap_or_else(|| DEFAULT_AMQP_URL.to_string()),
            api_url: read("RABBITMQ_API_URL"),
            prefetch,
            consume_queue: JOBS_QUEUE,
        }
    }
}

async fn start_consumer(channel: &Channel, queue: &str) -> Result<Consumer, DomainError> {
    channel
        .basic_consume(
            ShortString::from(queue),
            ShortString::from(CONSUMER_TAG),
            BasicConsumeOptions::default(),
            FieldTable::default(),
        )
        .await
        .map_err(map_amqp_error)
}

pub struct AmqpQueue {
    pub(super) config: AmqpConfig,
    pub(super) link: Mutex<Option<(Connection, Channel)>>,
    pub(super) consumer: Mutex<Option<Consumer>>,
    pub(super) deliveries: StdMutex<HashMap<Uuid, Acker>>,
    pub(super) api: Option<QueueApi>,
}

impl AmqpQueue {
    pub async fn connect(config: AmqpConfig) -> Result<Self, DomainError> {
        let api = config.api_url.as_deref().map(QueueApi::new).transpose()?;
        let queue = Self {
            config,
            link: Mutex::new(None),
            consumer: Mutex::new(None),
            deliveries: StdMutex::new(HashMap::new()),
            api,
        };
        queue.get_channel().await?;
        Ok(queue)
    }

    pub(super) async fn get_channel(&self) -> Result<Channel, DomainError> {
        let mut link = self.link.lock().await;
        if let Some((connection, channel)) = link.as_ref() {
            if connection.status().connected() && channel.status().connected() {
                return Ok(channel.clone());
            }
        }
        let opened = open_channel(&self.config.url, self.config.prefetch).await?;
        let channel = opened.1.clone();
        *link = Some(opened);
        *self.consumer.lock().await = None;
        self.lock_deliveries().clear();
        Ok(channel)
    }

    pub(super) fn lock_deliveries(&self) -> std::sync::MutexGuard<'_, HashMap<Uuid, Acker>> {
        self.deliveries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub(super) async fn publish(
        &self,
        queue: &str,
        message: JobMessage,
        priority: u8,
    ) -> Result<(), DomainError> {
        let channel = self.get_channel().await?;
        let properties = BasicProperties::default()
            .with_delivery_mode(PERSISTENT_DELIVERY)
            .with_priority(priority);
        let body = build_body(message);
        let confirm = channel
            .basic_publish(
                ShortString::from(""),
                ShortString::from(queue),
                BasicPublishOptions::default(),
                body.as_bytes(),
                properties,
            )
            .await
            .map_err(map_amqp_error)?;
        let confirmation = confirm.await.map_err(map_amqp_error)?;
        if confirmation.is_nack() {
            return Err(DomainError::Upstream(format!(
                "RabbitMQ refused job {} on queue {queue}. Check the broker memory and disk alarms.",
                message.job_id
            )));
        }
        Ok(())
    }

    pub(super) async fn fetch_next_message(
        &self,
        timeout: Duration,
    ) -> Result<Option<NextMessage>, DomainError> {
        let channel = self.get_channel().await?;
        let mut consumer = self.consumer.lock().await;
        if consumer.is_none() {
            *consumer = Some(start_consumer(&channel, self.config.consume_queue).await?);
        }
        let Some(active) = consumer.as_mut() else {
            return Ok(None);
        };
        let delivery = match tokio::time::timeout(timeout, active.next()).await {
            Err(_) => return Ok(None),
            Ok(Some(Ok(delivery))) => delivery,
            Ok(other) => {
                *consumer = None;
                return other.map_or(Ok(None), |failed| {
                    failed.map(|_| None).map_err(map_amqp_error)
                });
            }
        };
        let Some(message) = read_body(&delivery.data) else {
            let options = BasicNackOptions {
                requeue: false,
                ..BasicNackOptions::default()
            };
            delivery.acker.nack(options).await.map_err(map_amqp_error)?;
            return Ok(None);
        };
        Ok(Some(NextMessage {
            message,
            priority: (*delivery.properties.priority()).unwrap_or_default(),
            acker: delivery.acker,
            is_redelivered: delivery.redelivered,
        }))
    }

    pub(super) async fn ack_delivery(acker: &Acker) -> Result<(), DomainError> {
        acker
            .ack(BasicAckOptions::default())
            .await
            .map_err(map_amqp_error)?;
        Ok(())
    }
}
