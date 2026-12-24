use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::port::Result;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrandProfile {
    #[serde(default)]
    pub countries: Vec<String>,
}

#[async_trait]
pub trait BrandRepository: Send + Sync {
    async fn find_brand(&self, workspace_id: Uuid) -> Result<BrandProfile>;
    async fn save_countries(&self, workspace_id: Uuid, countries: &[String]) -> Result<()>;
    async fn list_followed_names(&self, workspace_id: Uuid) -> Result<Vec<String>>;
    async fn save_followed_name(&self, workspace_id: Uuid, name: &str) -> Result<()>;
    async fn delete_followed_name(&self, workspace_id: Uuid, name: &str) -> Result<()>;
}
