use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::port::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AiWork {
    Post,
    Check,
    Carousel,
    Article,
    Email,
    Brand,
    Ad,
    Question,
    Video,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct AiTask {
    pub work: AiWork,
    pub workspace_id: Option<Uuid>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct AiCost {
    #[serde(flatten)]
    pub task: AiTask,
    pub dollars: f64,
}

#[async_trait]
pub trait AiCostRepository: Send + Sync {
    async fn save_cost(&self, cost: &AiCost) -> Result<()>;
}
