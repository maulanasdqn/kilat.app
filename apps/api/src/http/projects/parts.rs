use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::routing::{post, put};
use axum::{Json, Router};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::project::{PartDraft, Project};
use serde::Deserialize;
use uuid::Uuid;

use super::{find_project, get_repository, save_change, LATE_CHANGE, SAVE_TRIES};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::valid_json::ValidJson;
use crate::http::AppState;

const FULL_STATUS: &str = "This status has cards. Choose the new status of these cards first.";

#[derive(Deserialize, utoipa::ToSchema)]
pub struct StatusPlace {
    pub place: usize,
}

#[derive(Deserialize, utoipa::IntoParams)]
pub struct StatusEnd {
    pub to: Option<Uuid>,
}

pub fn build_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/projects/{id}/statuses", post(add_status))
        .route(
            "/projects/{id}/statuses/{part}",
            put(update_status).delete(delete_status),
        )
        .route("/projects/{id}/statuses/{part}/place", put(move_status))
        .route("/projects/{id}/labels", post(add_label))
        .route(
            "/projects/{id}/labels/{part}",
            put(update_label).delete(delete_label),
        )
}

#[utoipa::path(post, path = "/api/v1/projects/{id}/statuses", tag = "Projects",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Project ID")),
    request_body = PartDraft,
    responses((status = 200, body = Project), (status = 400, description = "Bad name")))]
pub async fn add_status(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(draft): ValidJson<PartDraft>,
) -> ApiResult<Json<Project>> {
    let change = |project: &mut Project| project.add_status(&draft);
    save_change(&state, (&member, id), change).await
}

#[utoipa::path(put, path = "/api/v1/projects/{id}/statuses/{part}", tag = "Projects",
    security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Project ID"), ("part" = Uuid, Path, description = "Status ID")),
    request_body = PartDraft,
    responses((status = 200, body = Project), (status = 400, description = "Bad name"),
              (status = 404, description = "Not found")))]
pub async fn update_status(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path((id, part)): Path<(Uuid, Uuid)>,
    ValidJson(draft): ValidJson<PartDraft>,
) -> ApiResult<Json<Project>> {
    let change = |project: &mut Project| project.update_status(part, &draft);
    save_change(&state, (&member, id), change).await
}

#[utoipa::path(put, path = "/api/v1/projects/{id}/statuses/{part}/place", tag = "Projects",
    security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Project ID"), ("part" = Uuid, Path, description = "Status ID")),
    request_body = StatusPlace,
    responses((status = 200, body = Project), (status = 404, description = "Not found")))]
pub async fn move_status(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path((id, part)): Path<(Uuid, Uuid)>,
    ValidJson(body): ValidJson<StatusPlace>,
) -> ApiResult<Json<Project>> {
    let change = |project: &mut Project| project.move_status(part, body.place);
    save_change(&state, (&member, id), change).await
}

#[utoipa::path(delete, path = "/api/v1/projects/{id}/statuses/{part}", tag = "Projects",
    security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Project ID"), ("part" = Uuid, Path, description = "Status ID"), StatusEnd),
    responses((status = 200, body = Project, description = "The cards have the new status"),
              (status = 400, description = "A status of the template, or cards with no new status"),
              (status = 404, description = "Not found")))]
pub async fn delete_status(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path((id, part)): Path<(Uuid, Uuid)>,
    Query(end): Query<StatusEnd>,
) -> ApiResult<Json<Project>> {
    let projects = get_repository(&state);
    for _ in 0..SAVE_TRIES {
        let mut project = find_project(&state, (&member, id)).await?;
        project.remove_status(part, end.to)?;
        if projects.delete_status(&project, (part, end.to)).await? {
            project.version += 1;
            return Ok(Json(project));
        }
        let cards = projects.list_cards(id).await?;
        if end.to.is_none() && cards.iter().any(|card| card.status_id == part) {
            return Err(DomainError::InvalidInput(FULL_STATUS.to_string()).into());
        }
    }
    Err(DomainError::AlreadyExists(LATE_CHANGE.to_string()).into())
}

#[utoipa::path(post, path = "/api/v1/projects/{id}/labels", tag = "Projects",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Project ID")),
    request_body = PartDraft,
    responses((status = 200, body = Project), (status = 400, description = "Bad name")))]
pub async fn add_label(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(draft): ValidJson<PartDraft>,
) -> ApiResult<Json<Project>> {
    let change = |project: &mut Project| project.add_label(&draft).map(|_| ());
    save_change(&state, (&member, id), change).await
}

#[utoipa::path(put, path = "/api/v1/projects/{id}/labels/{part}", tag = "Projects",
    security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Project ID"), ("part" = Uuid, Path, description = "Label ID")),
    request_body = PartDraft,
    responses((status = 200, body = Project), (status = 400, description = "Bad name"),
              (status = 404, description = "Not found")))]
pub async fn update_label(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path((id, part)): Path<(Uuid, Uuid)>,
    ValidJson(draft): ValidJson<PartDraft>,
) -> ApiResult<Json<Project>> {
    let change = |project: &mut Project| project.update_label(part, &draft);
    save_change(&state, (&member, id), change).await
}

#[utoipa::path(delete, path = "/api/v1/projects/{id}/labels/{part}", tag = "Projects",
    security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Project ID"), ("part" = Uuid, Path, description = "Label ID")),
    responses((status = 200, body = Project, description = "No card has the label")))]
pub async fn delete_label(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path((id, part)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<Project>> {
    let change = |project: &mut Project| {
        project.remove_label(part);
        Ok(())
    };
    save_change(&state, (&member, id), change).await
}
