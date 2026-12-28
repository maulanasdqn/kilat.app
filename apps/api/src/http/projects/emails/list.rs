use std::collections::HashSet;
use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::Json;
use chrono::{DateTime, NaiveDate, Utc};
use chrono_tz::Tz;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::next_email::{ClosedAddress, WaitingEmail};
use kilat_core::domain::project::{Project, ProjectTemplate, StatusType};
use kilat_core::domain::project_card::ProjectCard;
use serde::Serialize;
use uuid::Uuid;

use super::super::{find_project, get_repository};
use super::view::find_email_price;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::marketing::post_plans::load_shown_zone;
use crate::http::marketing::post_waiting::WaitingQuery;
use crate::http::AppState;

const MOST_MISSING: usize = 50;

#[derive(Serialize, utoipa::ToSchema)]
pub struct EmailRow {
    pub card_id: Uuid,
    pub title: String,
    pub turn: i64,
    pub subject: Option<String>,
    pub value: Option<i64>,
    pub quiet_days: Option<i64>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct MissingAddress {
    pub card_id: Uuid,
    pub title: String,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct EmailList {
    pub emails: Vec<EmailRow>,
    pub missing: Vec<MissingAddress>,
    pub closed: Vec<String>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct ProjectEmails {
    pub project_id: Uuid,
    pub name: String,
    pub count: usize,
}

fn count_days(sent_at: DateTime<Utc>, (zone, today): (Tz, NaiveDate)) -> i64 {
    let day = sent_at.with_timezone(&zone).date_naive();
    (today - day).num_days().max(0)
}

impl EmailRow {
    fn build(email: WaitingEmail, time: (Tz, NaiveDate)) -> Self {
        let sent_at = email.last_sent_at;
        Self {
            card_id: email.card.id,
            title: email.card.fields.title,
            turn: email.turn,
            subject: email.subject,
            value: email.card.fields.value,
            quiet_days: sent_at.map(|sent_at| count_days(sent_at, time)),
        }
    }
}

async fn load_cards(
    state: &AppState,
    due: Vec<ProjectCard>,
    drafts: impl Iterator<Item = (Uuid, Uuid)> + Send,
) -> Result<Vec<ProjectCard>, DomainError> {
    let mut known: HashSet<Uuid> = due.iter().map(|card| card.id).collect();
    let mut cards = due;
    for (project_id, card_id) in drafts {
        if known.insert(card_id) {
            let card = get_repository(state).find_card(project_id, card_id);
            cards.extend(card.await?);
        }
    }
    Ok(cards)
}

async fn list_waiting(
    state: &AppState,
    workspace_id: Uuid,
    (projects, today): (&[Project], NaiveDate),
) -> Result<Vec<WaitingEmail>, DomainError> {
    if projects.is_empty() || find_email_price(state).is_none() {
        return Ok(Vec::new());
    }
    let repository = get_repository(state);
    let ids: Vec<Uuid> = projects.iter().map(|project| project.id).collect();
    let mut due = repository.list_due_cards(workspace_id, today).await?;
    due.retain(|card| ids.contains(&card.project_id));
    let due_ids: Vec<Uuid> = due.iter().map(|card| card.id).collect();
    let emails = repository.list_emails((&ids, &due_ids)).await?;
    if emails.is_empty() {
        return Ok(Vec::new());
    }
    let closed = repository.list_closed(workspace_id).await?;
    let drafts = emails.iter().map(|email| (email.project_id, email.card_id));
    let cards = load_cards(state, due, drafts).await?;
    let open = cards.iter().filter(|card| {
        let is_closed = |row: &ClosedAddress| row.is_for(card);
        !closed.iter().any(is_closed)
    });
    let waiting = open.filter_map(|card| {
        let project = projects.iter().find(|row| row.id == card.project_id)?;
        WaitingEmail::build((project, card), &emails, today)
    });
    let mut waiting: Vec<WaitingEmail> = waiting.collect();
    waiting.sort_by_key(|email| (email.turn, email.card.number));
    Ok(waiting)
}

pub async fn count_emails(
    state: &AppState,
    workspace_id: Uuid,
    today: NaiveDate,
) -> Result<Vec<ProjectEmails>, DomainError> {
    if find_email_price(state).is_none() {
        return Ok(Vec::new());
    }
    let sums = get_repository(state).list_projects(workspace_id).await?;
    let projects = sums.into_iter().map(|sum| sum.project);
    let projects: Vec<Project> = projects
        .filter(|row| row.template == ProjectTemplate::Sales && row.archived_at.is_none())
        .collect();
    let emails = list_waiting(state, workspace_id, (&projects, today)).await?;
    let counted = projects.into_iter().map(|project| {
        let own = emails
            .iter()
            .filter(|row| row.card.project_id == project.id);
        ProjectEmails {
            count: own.count(),
            project_id: project.id,
            name: project.name,
        }
    });
    Ok(counted.filter(|row| row.count > 0).collect())
}

fn list_missing(project: &Project, cards: Vec<ProjectCard>) -> Vec<MissingAddress> {
    let is_waiting = |card: &ProjectCard| {
        let status = project.find_status(card.status_id);
        status.is_some_and(|status| status.status_type == StatusType::Waiting)
    };
    let empty = cards.into_iter();
    let empty = empty.filter(|card| card.fields.email.is_empty() && is_waiting(card));
    let rows = empty.map(|card| MissingAddress {
        card_id: card.id,
        title: card.fields.title,
    });
    rows.take(MOST_MISSING).collect()
}

#[utoipa::path(get, path = "/api/v1/projects/{id}/emails", tag = "Projects",
    security(("api_key" = [])), params(WaitingQuery, ("id" = Uuid, Path, description = "Project ID")),
    responses((status = 200, body = EmailList, description = "The emails that wait for a person. kilat never sends them"),
              (status = 404, description = "Not found")))]
pub async fn get_emails(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Query(query): Query<WaitingQuery>,
) -> ApiResult<Json<EmailList>> {
    let project = find_project(&state, (&member, id)).await?;
    let zone = load_shown_zone(&state, &member, query.time_zone).await?;
    let today = Utc::now().with_timezone(&zone).date_naive();
    let repository = get_repository(&state);
    let cards = repository.list_cards(id).await?;
    let closed = repository.list_closed(member.workspace_id).await?;
    let closed = closed.into_iter().filter(|row| row.project_id == id);
    let projects = std::slice::from_ref(&project);
    let emails = list_waiting(&state, member.workspace_id, (projects, today)).await?;
    let rows = emails.into_iter();
    Ok(Json(EmailList {
        emails: rows
            .map(|email| EmailRow::build(email, (zone, today)))
            .collect(),
        missing: list_missing(&project, cards),
        closed: closed.map(|row| row.company).collect(),
    }))
}
