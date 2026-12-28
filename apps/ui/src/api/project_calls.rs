use serde::Serialize;
use serde_json::json;
use serde_json::Value;

use crate::api::client::delete_quiet;
use crate::api::client::fetch_json;
use crate::api::client::send_json;
use crate::api::client::update_json;
use crate::api::client::update_quiet;
use crate::api::client::ApiError;
use crate::api::project_types::Board;
use crate::api::project_types::CardTurn;
use crate::api::project_types::PartDraft;
use crate::api::project_types::Project;
use crate::api::project_types::ProjectCard;
use crate::api::project_types::ProjectDraft;
use crate::api::project_types::ProjectRow;
use crate::api::project_types::ProjectView;

const PROJECTS: &str = "/projects";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartKind {
    Statuses,
    Labels,
}

impl PartKind {
    fn build_path(self, project_id: &str) -> String {
        let name = match self {
            Self::Statuses => "statuses",
            Self::Labels => "labels",
        };
        format!("{PROJECTS}/{project_id}/{name}")
    }
}

pub async fn list_projects() -> Result<Vec<ProjectRow>, ApiError> {
    fetch_json(PROJECTS).await
}

pub async fn create_project(draft: &ProjectDraft) -> Result<Project, ApiError> {
    send_json(PROJECTS, draft).await
}

pub async fn load_board(id: String) -> Result<Board, ApiError> {
    fetch_json(&format!("{PROJECTS}/{id}")).await
}

pub async fn rename_project(id: &str, name: &str) -> Result<Project, ApiError> {
    update_json(&format!("{PROJECTS}/{id}"), &json!({ "name": name })).await
}

pub async fn move_project(id: &str, is_archived: bool) -> Result<Project, ApiError> {
    let body = json!({ "is_archived": is_archived });
    update_json(&format!("{PROJECTS}/{id}/archive"), &body).await
}

pub async fn save_view(id: &str, view: ProjectView) -> Result<(), ApiError> {
    let body = json!({ "view": view });
    update_quiet(&format!("{PROJECTS}/{id}/view"), &body).await
}

pub async fn save_part(
    (project_id, kind): (&str, PartKind),
    id: Option<&str>,
    draft: &PartDraft,
) -> Result<Project, ApiError> {
    let path = kind.build_path(project_id);
    match id {
        Some(id) => update_json(&format!("{path}/{id}"), draft).await,
        None => send_json(&path, draft).await,
    }
}

pub async fn move_status(project_id: &str, id: &str, place: usize) -> Result<Project, ApiError> {
    let path = PartKind::Statuses.build_path(project_id);
    update_json(&format!("{path}/{id}/place"), &json!({ "place": place })).await
}

pub async fn delete_part(
    (project_id, kind): (&str, PartKind),
    id: &str,
    to: Option<&str>,
) -> Result<(), ApiError> {
    let path = kind.build_path(project_id);
    let end = to.map(|to| format!("?to={to}")).unwrap_or_default();
    delete_quiet(&format!("{path}/{id}{end}")).await
}

pub fn build_card_path(project_id: &str, id: &str) -> String {
    format!("{PROJECTS}/{project_id}/cards/{id}")
}

pub async fn load_card(project_id: &str, id: &str) -> Result<ProjectCard, ApiError> {
    fetch_json(&build_card_path(project_id, id)).await
}

pub async fn create_card(project_id: &str, body: &Value) -> Result<ProjectCard, ApiError> {
    send_json(&format!("{PROJECTS}/{project_id}/cards"), body).await
}

pub async fn update_card<B: Serialize>(
    (project_id, id): (&str, &str),
    body: &B,
) -> Result<ProjectCard, ApiError> {
    update_json(&build_card_path(project_id, id), body).await
}

pub async fn move_card(project_id: &str, turn: &CardTurn) -> Result<ProjectCard, ApiError> {
    let path = build_card_path(project_id, &turn.card_id);
    update_json(&format!("{path}/place"), turn).await
}

pub async fn delete_card(project_id: &str, id: &str) -> Result<(), ApiError> {
    delete_quiet(&build_card_path(project_id, id)).await
}
