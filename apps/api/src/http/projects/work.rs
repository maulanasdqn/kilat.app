use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{delete, get};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use chrono_tz::Tz;
use kilat_core::domain::card_news::NewsKind;
use kilat_core::domain::due_card::DueCard;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::project::{Project, ProjectTemplate};
use kilat_core::domain::project_card::ProjectCard;
use serde::Serialize;
use uuid::Uuid;

use super::cards::CardPath;
use super::emails::list::{count_emails, ProjectEmails};
use super::people::{list_people, ProjectPerson};
use super::{find_project, get_repository};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::marketing::post_plans::load_shown_zone;
use crate::http::marketing::post_waiting::WaitingQuery;
use crate::http::AppState;

#[derive(Serialize, utoipa::ToSchema)]
pub struct WorkCard {
    pub id: Uuid,
    pub project_id: Uuid,
    pub number: i64,
    pub title: String,
    pub detail: String,
    pub days_late: i64,
    pub template: ProjectTemplate,
    pub status_id: Uuid,
    pub done_status_id: Option<Uuid>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct WorkNews {
    pub kind: NewsKind,
    pub project_id: Uuid,
    pub card_id: Uuid,
    pub number: i64,
    pub title: String,
    pub text: String,
    pub from: Option<String>,
    pub created_at: DateTime<Utc>,
    pub minutes_ago: i64,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct ProjectWork {
    pub cards: Vec<WorkCard>,
    pub news: Vec<WorkNews>,
    pub emails: Vec<ProjectEmails>,
}

pub fn build_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/projects/work", get(get_work))
        .route("/projects/{id}/cards/{card}/news", delete(delete_news))
}

impl From<DueCard> for WorkCard {
    fn from(due: DueCard) -> Self {
        Self {
            detail: due.format_detail(),
            days_late: due.days_late,
            template: due.project.template,
            status_id: due.card.status_id,
            done_status_id: due.project.find_done_status(),
            id: due.card.id,
            project_id: due.card.project_id,
            number: due.card.number,
            title: due.card.fields.title,
        }
    }
}

fn is_for(card: &ProjectCard, person_id: Option<Uuid>, people: &[ProjectPerson]) -> bool {
    let find = |id: Uuid| people.iter().find(|person| person.id == id);
    match card.fields.person_id.and_then(find) {
        Some(person) => Some(person.id) == person_id,
        None => person_id.and_then(find).is_none_or(|own| own.is_owner),
    }
}

async fn find_projects(
    state: &AppState,
    workspace_id: Uuid,
    ids: impl Iterator<Item = Uuid> + Send,
) -> Result<HashMap<Uuid, Project>, DomainError> {
    let mut found = HashMap::new();
    for id in ids {
        if found.contains_key(&id) {
            continue;
        }
        if let Some(project) = get_repository(state).find_project(workspace_id, id).await? {
            found.insert(id, project);
        }
    }
    Ok(found)
}

pub async fn load_due_cards(
    state: &AppState,
    (workspace_id, person_id): (Uuid, Option<Uuid>),
    (zone, now): (Tz, DateTime<Utc>),
) -> Result<Vec<DueCard>, DomainError> {
    let today = now.with_timezone(&zone).date_naive();
    let cards = get_repository(state).list_due_cards(workspace_id, today);
    let mut cards = cards.await?;
    if cards.is_empty() {
        return Ok(Vec::new());
    }
    let people = list_people(state, workspace_id).await?;
    cards.retain(|card| is_for(card, person_id, &people));
    let ids = cards.iter().map(|card| card.project_id);
    let projects = find_projects(state, workspace_id, ids).await?;
    let due = cards.into_iter().filter_map(|card| {
        let project = projects.get(&card.project_id)?;
        DueCard::build((project, card), (zone, now))
    });
    Ok(due.collect())
}

async fn load_news(state: &AppState, member: &WorkspaceMember) -> ApiResult<Vec<WorkNews>> {
    let Some(person_id) = member.person_id else {
        return Ok(Vec::new());
    };
    let rows = get_repository(state).list_news(person_id).await?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let people = list_people(state, member.workspace_id).await?;
    let ids = rows.iter().map(|row| row.project_id);
    let projects = find_projects(state, member.workspace_id, ids).await?;
    let mut found = Vec::new();
    for row in rows {
        let project = projects.get(&row.project_id);
        if project.is_none_or(|project| project.archived_at.is_some()) {
            continue;
        }
        let card = get_repository(state).find_card(row.project_id, row.card_id);
        let Some(card) = card.await? else {
            continue;
        };
        let mut senders = people.iter();
        let from = senders.find(|person| Some(person.id) == row.from_id);
        found.push(WorkNews {
            kind: row.kind,
            project_id: row.project_id,
            card_id: row.card_id,
            number: card.number,
            title: card.fields.title,
            text: row.text,
            from: from.map(|person| person.email.clone()),
            created_at: row.created_at,
            minutes_ago: (Utc::now() - row.created_at).num_minutes(),
        });
    }
    Ok(found)
}

#[utoipa::path(get, path = "/api/v1/projects/work", tag = "Projects", security(("api_key" = [])),
    params(WaitingQuery),
    responses((status = 200, body = ProjectWork, description = "The cards with a day of today or before, the news from the team, and the emails that wait")))]
pub async fn get_work(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Query(query): Query<WaitingQuery>,
) -> ApiResult<Json<ProjectWork>> {
    let zone = load_shown_zone(&state, &member, query.time_zone).await?;
    let owned = (member.workspace_id, member.person_id);
    let now = Utc::now();
    let cards = load_due_cards(&state, owned, (zone, now)).await?;
    let today = now.with_timezone(&zone).date_naive();
    Ok(Json(ProjectWork {
        cards: cards.into_iter().map(WorkCard::from).collect(),
        news: load_news(&state, &member).await?,
        emails: count_emails(&state, member.workspace_id, today).await?,
    }))
}

#[utoipa::path(delete, path = "/api/v1/projects/{id}/cards/{card}/news", tag = "Projects",
    security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Project ID"), ("card" = Uuid, Path, description = "Card ID")),
    responses((status = 204, description = "The person opened the card, and its news is gone"),
              (status = 404, description = "Not found")))]
pub async fn delete_news(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path((id, card)): CardPath,
) -> ApiResult<StatusCode> {
    find_project(&state, (&member, id)).await?;
    if member.person_id.is_some() {
        let news = get_repository(&state).delete_card_news(card, member.person_id);
        news.await?;
    }
    Ok(StatusCode::NO_CONTENT)
}
