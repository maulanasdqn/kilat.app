use async_trait::async_trait;
use serde::Deserialize;
use uuid::Uuid;

use super::card_email::CardEmailRepository;
use super::card_event::CardEventRepository;
use super::card_news::CardNewsRepository;
use super::port::Result;
use super::project::Project;
use super::project_card::{CardChange, CardFields, CardMove, CardSpot, ProjectCard};
use super::project_view::ProjectViewRepository;

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct CardSum {
    pub status_id: Uuid,
    #[serde(default)]
    pub value: Option<i64>,
    #[serde(default)]
    pub main_id: Option<Uuid>,
}

#[derive(Debug, Clone)]
pub struct ProjectSum {
    pub project: Project,
    pub open_count: usize,
    pub open_value: i64,
}

impl ProjectSum {
    #[must_use]
    pub fn build(project: Project, cards: &[CardSum]) -> Self {
        let is_open = |card: &&CardSum| {
            let status = project.find_status(card.status_id);
            card.main_id.is_none() && status.is_some_and(|status| status.status_type.is_open())
        };
        let open: Vec<&CardSum> = cards.iter().filter(is_open).collect();
        Self {
            open_count: open.len(),
            open_value: open.iter().filter_map(|card| card.value).sum(),
            project,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectEnd {
    Saved,
    Known,
    Full,
}

#[async_trait]
pub trait ProjectRepository:
    CardEmailRepository
    + CardEventRepository
    + CardNewsRepository
    + CompanyRepository
    + ProjectViewRepository
{
    async fn list_projects(&self, workspace_id: Uuid) -> Result<Vec<ProjectSum>>;
    async fn find_project(&self, workspace_id: Uuid, id: Uuid) -> Result<Option<Project>>;
    async fn create_project(&self, workspace_id: Uuid, project: &Project) -> Result<ProjectEnd>;
    async fn save_project(&self, project: &Project) -> Result<bool>;
    async fn delete_status(&self, project: &Project, pair: (Uuid, Option<Uuid>)) -> Result<bool>;
    async fn list_cards(&self, project_id: Uuid) -> Result<Vec<ProjectCard>>;
    async fn find_card(&self, project_id: Uuid, id: Uuid) -> Result<Option<ProjectCard>>;
    async fn create_card(&self, spot: CardSpot, fields: &CardFields)
        -> Result<Option<ProjectCard>>;
    async fn save_card(&self, id: Uuid, change: &CardChange) -> Result<()>;
    async fn move_card(&self, project_id: Uuid, turn: CardMove) -> Result<bool>;
    async fn delete_card(&self, project_id: Uuid, id: Uuid) -> Result<()>;
}

#[derive(Debug, Clone)]
pub struct CompanyKey {
    pub shop_id: Option<Uuid>,
    pub domain: String,
}

#[async_trait]
pub trait CompanyRepository: Send + Sync {
    async fn list_company_cards(
        &self,
        workspace_id: Uuid,
        key: &CompanyKey,
    ) -> Result<Vec<ProjectCard>>;
}
