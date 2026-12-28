use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::port::Result;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProjectView {
    #[default]
    Board,
    List,
}

#[async_trait]
pub trait ProjectViewRepository: Send + Sync {
    async fn find_view(&self, project_id: Uuid, person_id: Uuid) -> Result<ProjectView>;
    async fn save_view(&self, pair: (Uuid, Uuid), view: ProjectView) -> Result<()>;
}
