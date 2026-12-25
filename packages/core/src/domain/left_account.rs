use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::Deserialize;
use uuid::Uuid;

use super::port::Result;

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct LeavingAccount {
    pub brand_ids: Vec<Uuid>,
    pub account_ids: Vec<Uuid>,
    pub other_people: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct LeftAccount {
    pub person_id: Uuid,
    pub left_at: DateTime<Utc>,
    pub brand_ids: Vec<Uuid>,
}

#[async_trait]
pub trait LeftAccountRepository: Send + Sync {
    async fn load_leaving(&self, person_id: Uuid) -> Result<LeavingAccount>;
    async fn hide_account(&self, person_id: Uuid, now: DateTime<Utc>) -> Result<bool>;
    async fn find_left(&self, token_hash: &str, now: DateTime<Utc>) -> Result<Option<LeftAccount>>;
    async fn restore_account(&self, person_id: Uuid, now: DateTime<Utc>) -> Result<bool>;
}
