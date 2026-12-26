use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::port::Result;

pub const MAX_GUESTS: i64 = 5;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct YesGuest {
    pub id: Uuid,
    pub email: String,
    pub is_stopped: bool,
}

#[derive(Debug, Clone)]
pub struct GuestDraft {
    pub id: Uuid,
    pub workspace_id: Uuid,
    pub sender_id: Uuid,
    pub email: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GuestEnd {
    Saved,
    Known,
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkReader {
    Guest(Uuid),
    Owner(Uuid),
}

#[derive(Debug, Clone)]
pub struct YesLinkDraft {
    pub token_hash: String,
    pub workspace_id: Uuid,
    pub reader: LinkReader,
    pub email: String,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct YesLink {
    pub workspace_id: Uuid,
    pub email: String,
    pub guest_id: Option<Uuid>,
}

#[async_trait]
pub trait GuestRepository: Send + Sync {
    async fn list_guests(&self, workspace_id: Uuid) -> Result<Vec<YesGuest>>;
    async fn save_guest(&self, draft: &GuestDraft, max: i64) -> Result<GuestEnd>;
    async fn delete_guest(&self, workspace_id: Uuid, id: Uuid) -> Result<()>;
    async fn save_guest_stop(&self, id: Uuid, is_stopped: bool) -> Result<()>;
    async fn save_yes_link(&self, draft: &YesLinkDraft) -> Result<()>;
    async fn find_yes_link(&self, token_hash: &str) -> Result<Option<YesLink>>;
}
