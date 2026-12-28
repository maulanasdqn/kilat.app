pub mod cards;
pub mod companies;
pub mod emails;
pub mod events;
mod news;
pub mod parts;
mod people;
mod rows;
mod smaller;
pub mod views;
pub mod work;
pub mod work_mails;

use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, put};
use axum::{Json, Router};
use chrono::Utc;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::project::{find_currency, read_project_name, Project, ProjectDraft};
use kilat_core::domain::project_card::ProjectCard;
use kilat_core::domain::project_port::{ProjectEnd, ProjectRepository};
use kilat_core::domain::project_view::ProjectView;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::access::WorkspaceMember;
use super::error::ApiResult;
use super::marketing::build_missing_error;
use super::valid_json::ValidJson;
use super::AppState;
use people::{list_people, ProjectPerson};
use rows::ProjectRow;

const SAVE_TRIES: usize = 4;
const FULL_LIST: &str = "You have 50 projects. This is the highest number.";
const LATE_CHANGE: &str = "Another person changed this project. Try again.";

#[derive(Serialize, utoipa::ToSchema)]
pub struct ProjectBoard {
    pub project: Project,
    pub cards: Vec<ProjectCard>,
    pub people: Vec<ProjectPerson>,
    pub view: ProjectView,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct ProjectChange {
    pub name: String,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct ProjectShelf {
    pub is_archived: bool,
}

pub fn build_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/projects", get(list_projects).post(create_project))
        .route("/projects/{id}", get(get_project).put(update_project))
        .route("/projects/{id}/archive", put(move_project))
        .merge(parts::build_routes())
        .merge(cards::build_routes())
        .merge(events::build_routes())
        .merge(emails::build_routes())
        .merge(views::build_routes())
        .merge(work::build_routes())
}

fn get_repository(state: &AppState) -> &dyn ProjectRepository {
    state.marketing.boards.projects.as_ref()
}

async fn find_project(
    state: &AppState,
    (member, id): (&WorkspaceMember, Uuid),
) -> Result<Project, DomainError> {
    let found = get_repository(state).find_project(member.workspace_id, id);
    found
        .await?
        .ok_or_else(|| build_missing_error("project", id))
}

async fn save_change(
    state: &AppState,
    pair: (&WorkspaceMember, Uuid),
    change: impl Fn(&mut Project) -> Result<(), DomainError> + Send + Sync,
) -> ApiResult<Json<Project>> {
    for _ in 0..SAVE_TRIES {
        let mut project = find_project(state, pair).await?;
        change(&mut project)?;
        if get_repository(state).save_project(&project).await? {
            project.version += 1;
            return Ok(Json(project));
        }
    }
    Err(DomainError::AlreadyExists(LATE_CHANGE.to_string()).into())
}

#[utoipa::path(get, path = "/api/v1/projects", tag = "Projects", security(("api_key" = [])),
    responses((status = 200, body = [ProjectRow], description = "The projects of the account, the newest first")))]
pub async fn list_projects(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<Vec<ProjectRow>>> {
    let sums = get_repository(&state).list_projects(member.workspace_id);
    let rows = sums.await?.into_iter().map(ProjectRow::from);
    Ok(Json(rows.collect()))
}

#[utoipa::path(post, path = "/api/v1/projects", tag = "Projects", security(("api_key" = [])),
    request_body = ProjectDraft,
    responses((status = 201, body = Project), (status = 400, description = "Bad name"),
              (status = 409, description = "A project has this short name")))]
pub async fn create_project(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    ValidJson(draft): ValidJson<ProjectDraft>,
) -> ApiResult<(StatusCode, Json<Project>)> {
    let brand = state.marketing.brands.find_brand(member.workspace_id);
    let currency = find_currency(&brand.await?.countries);
    let project = draft.build_project(currency, Utc::now())?;
    let end = get_repository(&state).create_project(member.workspace_id, &project);
    match end.await? {
        ProjectEnd::Saved => Ok((StatusCode::CREATED, Json(project))),
        ProjectEnd::Full => Err(DomainError::InvalidInput(FULL_LIST.to_string()).into()),
        ProjectEnd::Known => Err(DomainError::AlreadyExists(format!(
            "You have a project with the short name {}. Write a different one.",
            project.short_name
        ))
        .into()),
    }
}

#[utoipa::path(get, path = "/api/v1/projects/{id}", tag = "Projects", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Project ID")),
    responses((status = 200, body = ProjectBoard, description = "The project, its cards with no text, and the people of the team"),
              (status = 404, description = "Not found")))]
pub async fn get_project(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ProjectBoard>> {
    let project = find_project(&state, (&member, id)).await?;
    let cards = get_repository(&state).list_cards(id).await?;
    Ok(Json(ProjectBoard {
        cards: cards.into_iter().map(ProjectCard::build_shown).collect(),
        people: list_people(&state, member.workspace_id).await?,
        view: views::find_view(&state, (&member, id)).await?,
        project,
    }))
}

#[utoipa::path(put, path = "/api/v1/projects/{id}", tag = "Projects", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Project ID")), request_body = ProjectChange,
    responses((status = 200, body = Project), (status = 404, description = "Not found")))]
pub async fn update_project(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(body): ValidJson<ProjectChange>,
) -> ApiResult<Json<Project>> {
    let name = read_project_name(&body.name)?;
    let change = |project: &mut Project| {
        project.name.clone_from(&name);
        Ok(())
    };
    save_change(&state, (&member, id), change).await
}

#[utoipa::path(put, path = "/api/v1/projects/{id}/archive", tag = "Projects",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Project ID")),
    request_body = ProjectShelf,
    responses((status = 200, body = Project), (status = 404, description = "Not found")))]
pub async fn move_project(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(body): ValidJson<ProjectShelf>,
) -> ApiResult<Json<Project>> {
    let archived_at = body.is_archived.then(Utc::now);
    let change = |project: &mut Project| {
        project.archived_at = archived_at;
        Ok(())
    };
    save_change(&state, (&member, id), change).await
}

#[derive(utoipa::OpenApi)]
#[openapi(paths(
    list_projects,
    create_project,
    get_project,
    update_project,
    move_project,
    parts::add_status,
    parts::update_status,
    parts::move_status,
    parts::delete_status,
    parts::add_label,
    parts::update_label,
    parts::delete_label,
    cards::add_card,
    cards::get_card,
    cards::update_card,
    cards::move_card,
    cards::delete_card,
    events::list_events,
    events::add_note,
    events::delete_note,
    views::save_view,
    work::get_work,
    work::delete_news
))]
pub struct ProjectDoc;
