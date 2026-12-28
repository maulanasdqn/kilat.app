use serde::Deserialize;
use serde_json::json;

use crate::api::client::delete_quiet;
use crate::api::client::fetch_json;
use crate::api::client::ApiError;
use crate::api::plan_calls::load_zone_value;
use crate::api::project_calls::move_card;
use crate::api::project_calls::update_card;
use crate::api::project_types::CardTurn;
use crate::api::project_types::ProjectCard;
use crate::api::project_types::ProjectTemplate;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NewsKind {
    Given,
    Note,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct WorkCard {
    pub id: String,
    pub project_id: String,
    pub number: i64,
    pub title: String,
    pub detail: String,
    pub days_late: i64,
    pub template: ProjectTemplate,
    pub status_id: String,
    pub done_status_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct WorkNews {
    pub kind: NewsKind,
    pub project_id: String,
    pub card_id: String,
    pub number: i64,
    pub title: String,
    pub text: String,
    pub from: Option<String>,
    pub created_at: String,
    pub minutes_ago: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ProjectEmails {
    pub project_id: String,
    pub name: String,
    pub count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct ProjectWork {
    pub cards: Vec<WorkCard>,
    pub news: Vec<WorkNews>,
    #[serde(default)]
    pub emails: Vec<ProjectEmails>,
}

impl ProjectWork {
    pub fn is_empty(&self) -> bool {
        self.cards.is_empty() && self.news.is_empty() && self.emails.is_empty()
    }
}

pub async fn load_work() -> Result<ProjectWork, ApiError> {
    let zone = load_zone_value().await;
    fetch_json(&format!("/projects/work?time_zone={zone}")).await
}

pub async fn delete_news(project_id: &str, card_id: &str) -> Result<(), ApiError> {
    delete_quiet(&format!("/projects/{project_id}/cards/{card_id}/news")).await
}

pub async fn move_issue(card: &WorkCard, status_id: &str) -> Result<ProjectCard, ApiError> {
    let turn = CardTurn {
        card_id: card.id.clone(),
        status_id: status_id.to_string(),
        place: 0,
    };
    move_card(&card.project_id, &turn).await
}

pub async fn save_card_day(card: &WorkCard, day: Option<String>) -> Result<ProjectCard, ApiError> {
    let body = json!({ "day": day });
    update_card((&card.project_id, &card.id), &body).await
}
