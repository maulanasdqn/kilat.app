use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::port::Result;

pub const REQUEST_DAYS: i64 = 30;
pub const MOST_REQUESTS: usize = 200;
const BACK_MINUTES: i64 = 10;
const START_MINUTES: i64 = 15;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestDraft {
    pub text: String,
    pub link: String,
    pub server: Option<String>,
    pub channel: Option<String>,
    pub written_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct DiscordRequest {
    pub id: Uuid,
    pub text: String,
    pub link: String,
    pub server: Option<String>,
    pub channel: Option<String>,
    pub written_at: DateTime<Utc>,
    pub saved_at: DateTime<Utc>,
    pub answered_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscordStart {
    pub key: String,
    pub person_id: Uuid,
    pub project_id: Uuid,
    pub started_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestEnd {
    Saved,
    Known,
    Full,
}

#[derive(Debug, Clone, Copy)]
pub struct OldRequests {
    pub saved_before: DateTime<Utc>,
    pub removed_before: DateTime<Utc>,
}

impl RequestDraft {
    pub fn build_request(self, person_id: Uuid, now: DateTime<Utc>) -> DiscordRequest {
        DiscordRequest {
            id: Uuid::new_v5(&person_id, self.link.as_bytes()),
            text: self.text,
            link: self.link,
            server: self.server,
            channel: self.channel,
            written_at: self.written_at,
            saved_at: now,
            answered_at: None,
        }
    }
}

impl DiscordStart {
    pub fn is_over(&self, now: DateTime<Utc>) -> bool {
        now - self.started_at > Duration::minutes(START_MINUTES)
    }
}

impl OldRequests {
    pub fn build(now: DateTime<Utc>) -> Self {
        Self {
            saved_before: now - Duration::days(REQUEST_DAYS),
            removed_before: now - Duration::minutes(BACK_MINUTES),
        }
    }
}

#[async_trait]
pub trait DiscordRepository: Send + Sync {
    async fn save_start(&self, start: &DiscordStart) -> Result<()>;
    async fn take_start(&self, key: &str) -> Result<Option<DiscordStart>>;
    async fn save_user(&self, person_id: Uuid, user_id: &str) -> Result<()>;
    async fn find_person(&self, user_id: &str) -> Result<Option<Uuid>>;
    async fn has_user(&self, person_id: Uuid) -> Result<bool>;
    async fn delete_user(&self, person_id: Uuid) -> Result<()>;
    async fn save_request(&self, person_id: Uuid, request: &DiscordRequest) -> Result<RequestEnd>;
    async fn list_requests(&self, person_id: Uuid) -> Result<Vec<DiscordRequest>>;
    async fn find_request(&self, person_id: Uuid, id: Uuid) -> Result<Option<DiscordRequest>>;
    async fn set_answered(&self, person_id: Uuid, id: Uuid) -> Result<()>;
    async fn set_removed(&self, person_id: Uuid, id: Uuid, is_removed: bool) -> Result<()>;
    async fn delete_old_requests(&self, old: OldRequests) -> Result<()>;
}

#[async_trait]
pub trait DiscordLogin: Send + Sync {
    fn build_page(&self, key: &str) -> String;
    async fn find_user(&self, code: &str) -> Result<Option<String>>;
}
