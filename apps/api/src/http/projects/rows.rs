use chrono::{DateTime, Utc};
use kilat_core::domain::project::ProjectTemplate;
use kilat_core::domain::project_port::ProjectSum;
use serde::Serialize;
use uuid::Uuid;

#[derive(Serialize, utoipa::ToSchema)]
pub struct ProjectRow {
    pub id: Uuid,
    pub name: String,
    pub short_name: String,
    pub template: ProjectTemplate,
    pub currency: String,
    pub open_count: usize,
    pub open_value: i64,
    pub archived_at: Option<DateTime<Utc>>,
}

impl From<ProjectSum> for ProjectRow {
    fn from(sum: ProjectSum) -> Self {
        let project = sum.project;
        Self {
            id: project.id,
            name: project.name,
            short_name: project.short_name,
            template: project.template,
            currency: project.currency,
            open_count: sum.open_count,
            open_value: sum.open_value,
            archived_at: project.archived_at,
        }
    }
}
