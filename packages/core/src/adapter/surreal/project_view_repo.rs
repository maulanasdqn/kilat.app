use async_trait::async_trait;
use serde_json::json;
use uuid::Uuid;

use super::SurrealFolderRepository;
use crate::domain::port::Result;
use crate::domain::project_view::{ProjectView, ProjectViewRepository};

const FIND_VIEW: &str = "SELECT view FROM project_views \
    WHERE project_id = $project_id AND person_id = $person_id LIMIT 1";
const SAVE_VIEW: &str = "UPSERT project_views SET project_id = $project_id, \
    person_id = $person_id, view = $view \
    WHERE project_id = $project_id AND person_id = $person_id RETURN NONE";

#[derive(serde::Deserialize)]
struct ViewRow {
    view: ProjectView,
}

#[async_trait]
impl ProjectViewRepository for SurrealFolderRepository {
    async fn find_view(&self, project_id: Uuid, person_id: Uuid) -> Result<ProjectView> {
        let vars = json!({ "project_id": project_id, "person_id": person_id });
        let row: Option<ViewRow> = self.store.find_row(FIND_VIEW, vars).await?;
        Ok(row.map(|row| row.view).unwrap_or_default())
    }

    async fn save_view(
        &self,
        (project_id, person_id): (Uuid, Uuid),
        view: ProjectView,
    ) -> Result<()> {
        let vars = json!({ "project_id": project_id, "person_id": person_id, "view": view });
        self.store.run(SAVE_VIEW, vars).await
    }
}
