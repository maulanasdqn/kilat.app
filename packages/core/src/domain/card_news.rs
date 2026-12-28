use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::port::Result;
use super::project_card::ProjectCard;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum NewsKind {
    Given,
    Note,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardNews {
    pub kind: NewsKind,
    pub person_id: Uuid,
    pub workspace_id: Uuid,
    pub project_id: Uuid,
    pub card_id: Uuid,
    #[serde(default)]
    pub from_id: Option<Uuid>,
    #[serde(default)]
    pub note_id: Option<Uuid>,
    #[serde(default)]
    pub text: String,
    pub created_at: DateTime<Utc>,
}

#[async_trait]
pub trait CardNewsRepository: Send + Sync {
    async fn save_news(&self, news: &CardNews) -> Result<()>;
    async fn list_news(&self, person_id: Uuid) -> Result<Vec<CardNews>>;
    async fn delete_card_news(&self, card_id: Uuid, person_id: Option<Uuid>) -> Result<()>;
    async fn delete_note_news(&self, note_id: Uuid) -> Result<()>;
    async fn list_unsent_news(&self, since: DateTime<Utc>) -> Result<Vec<CardNews>>;
    async fn take_unsent_news(
        &self,
        person_id: Uuid,
        since: DateTime<Utc>,
    ) -> Result<Vec<CardNews>>;
    async fn list_due_cards(
        &self,
        workspace_id: Uuid,
        today: NaiveDate,
    ) -> Result<Vec<ProjectCard>>;
}
