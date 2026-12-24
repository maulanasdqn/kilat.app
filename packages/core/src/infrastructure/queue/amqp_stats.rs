use lapin::options::QueueDeclareOptions;
use lapin::types::{FieldTable, ShortString};
use reqwest::Url;
use serde::Deserialize;

use super::amqp_message::{DEAD_QUEUE, DELAY_PREFIX, JOBS_QUEUE};
use super::amqp_queue::AmqpQueue;
use super::amqp_topology::map_amqp_error;
use crate::domain::entity::QueueStats;
use crate::domain::error::DomainError;

const QUEUES_PATH: &str = "api/queues/%2F?columns=name,messages_ready,messages_unacknowledged";

#[derive(Deserialize)]
struct QueueRow {
    name: String,
    #[serde(default)]
    messages_ready: u64,
    #[serde(default)]
    messages_unacknowledged: u64,
}

pub struct QueueApi {
    http: reqwest::Client,
    base: Url,
    username: String,
    password: String,
}

fn map_api_error(err: impl std::fmt::Display) -> DomainError {
    DomainError::Upstream(format!(
        "The RabbitMQ API did not answer: {err}. Check RABBITMQ_API_URL."
    ))
}

impl QueueApi {
    pub fn new(api_url: &str) -> Result<Self, DomainError> {
        let mut base = Url::parse(api_url).map_err(map_api_error)?;
        let username = base.username().to_string();
        let password = base.password().map(decode_part).unwrap_or_default();
        let _ = base.set_username("");
        let _ = base.set_password(None);
        Ok(Self {
            http: reqwest::Client::new(),
            base,
            username: decode_part(&username),
            password,
        })
    }

    pub async fn fetch_stats(&self) -> Result<QueueStats, DomainError> {
        let url = self.base.join(QUEUES_PATH).map_err(map_api_error)?;
        let request = self
            .http
            .get(url)
            .basic_auth(&self.username, Some(&self.password));
        let response = request.send().await.map_err(map_api_error)?;
        let rows: Vec<QueueRow> = response
            .error_for_status()
            .map_err(map_api_error)?
            .json()
            .await
            .map_err(map_api_error)?;
        Ok(build_stats(&rows))
    }
}

fn decode_part(part: &str) -> String {
    decode_percent(part)
}

fn decode_percent(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        let hex = bytes
            .get(index + 1..index + 3)
            .and_then(|pair| std::str::from_utf8(pair).ok());
        match (
            bytes[index],
            hex.and_then(|pair| u8::from_str_radix(pair, 16).ok()),
        ) {
            (b'%', Some(byte)) => {
                decoded.push(byte);
                index += 3;
            }
            (byte, _) => {
                decoded.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8_lossy(&decoded).into_owned()
}

fn build_stats(rows: &[QueueRow]) -> QueueStats {
    let find = |name: &str| rows.iter().find(|row| row.name == name);
    let jobs = find(JOBS_QUEUE);
    let pending = jobs.map_or(0, |row| row.messages_ready);
    let scheduled = rows
        .iter()
        .filter(|row| row.name.starts_with(DELAY_PREFIX))
        .map(|row| row.messages_ready)
        .sum();
    QueueStats {
        pending,
        pending_high: 0,
        pending_default: pending,
        pending_low: 0,
        processing: jobs.map_or(0, |row| row.messages_unacknowledged),
        scheduled,
        dead: find(DEAD_QUEUE).map_or(0, |row| row.messages_ready),
    }
}

impl AmqpQueue {
    pub(super) async fn load_counts(&self) -> Result<QueueStats, DomainError> {
        let channel = self.get_channel().await?;
        let options = QueueDeclareOptions {
            passive: true,
            ..QueueDeclareOptions::default()
        };
        let mut counts = Vec::new();
        for name in [JOBS_QUEUE, DEAD_QUEUE] {
            let queue = channel
                .queue_declare(ShortString::from(name), options, FieldTable::default())
                .await
                .map_err(map_amqp_error)?;
            counts.push(QueueRow {
                name: name.to_string(),
                messages_ready: u64::from(queue.message_count()),
                messages_unacknowledged: 0,
            });
        }
        Ok(build_stats(&counts))
    }
}
