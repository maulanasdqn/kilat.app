use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::port::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BrandOwner {
    pub person_id: Uuid,
    pub workspace_id: Uuid,
}

#[async_trait]
pub trait OwnBrandRepository: Send + Sync {
    async fn list_own_brands(&self, person_id: Uuid) -> Result<Vec<Uuid>>;
    async fn list_account_brands(&self, workspace_id: Uuid) -> Result<Vec<Uuid>>;
    async fn create_own_brand(&self, owner: BrandOwner, max: i64) -> Result<Option<Uuid>>;
    async fn open_own_brand(&self, token_hash: &str, workspace_id: Uuid) -> Result<bool>;
    async fn find_open_time(&self, person_id: Uuid) -> Result<Option<DateTime<Utc>>>;
    async fn find_post_brand(&self, person_id: Uuid, post_id: Uuid) -> Result<Option<Uuid>>;
}
