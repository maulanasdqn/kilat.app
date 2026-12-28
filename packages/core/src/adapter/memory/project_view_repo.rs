use async_trait::async_trait;
use uuid::Uuid;

use super::{lock, MemoryFolderRepository};
use crate::domain::port::Result;
use crate::domain::project_view::{ProjectView, ProjectViewRepository};

#[async_trait]
impl ProjectViewRepository for MemoryFolderRepository {
    async fn find_view(&self, project_id: Uuid, person_id: Uuid) -> Result<ProjectView> {
        let views = lock(&self.views);
        let view = views.get(&(project_id, person_id)).copied();
        Ok(view.unwrap_or_default())
    }

    async fn save_view(&self, pair: (Uuid, Uuid), view: ProjectView) -> Result<()> {
        lock(&self.views).insert(pair, view);
        Ok(())
    }
}
