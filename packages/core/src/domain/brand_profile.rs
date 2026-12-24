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
}
