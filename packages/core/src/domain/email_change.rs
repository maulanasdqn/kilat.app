use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::Deserialize;
use uuid::Uuid;

use super::port::Result;

#[derive(Debug, Clone)]
pub struct NewEmailDraft {
    pub person_id: Uuid,
    pub email: String,
    pub token_hash: String,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SavedEmail {
    pub old_email: String,
    pub email: String,
    pub account_id: Option<Uuid>,
}

#[async_trait]
pub trait EmailChangeRepository: Send + Sync {
    async fn save_new_email(&self, draft: &NewEmailDraft) -> Result<()>;
    async fn use_new_email(&self, person_id: Uuid, token_hash: &str) -> Result<Option<SavedEmail>>;
}
