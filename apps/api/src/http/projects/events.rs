use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, get};
use axum::{Json, Router};
use kilat_core::domain::card_event::{CardEvent, CardStep, MOST_EVENTS};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::project::Project;
use kilat_core::domain::project_card::ProjectCard;
use serde::Deserialize;
use uuid::Uuid;

use super::cards::{find_card, CardPath};
use super::news::save_note_news;
use super::{find_project, get_repository};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::marketing::build_missing_error;
use crate::http::valid_json::ValidJson;
use crate::http::AppState;

#[derive(Deserialize, utoipa::ToSchema)]
pub struct NoteDraft {
    pub text: String,
}

pub fn build_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/projects/{id}/cards/{card}/events",
            get(list_events).post(add_note),
        )
        .route(
            "/projects/{id}/cards/{card}/events/{event}",
            delete(delete_note),
        )
}

pub fn build_move(project: &Project, old: &ProjectCard, status_id: Uuid) -> Option<CardStep> {
    let find_name = |id: Uuid| project.find_status(id).map(|status| status.name.clone());
    let (from, to) = (find_name(old.status_id)?, find_name(status_id)?);
    (old.status_id != status_id).then_some(CardStep::Moved { from, to })
}

pub async fn save_step(
    state: &AppState,
    (member, card_id): (&WorkspaceMember, Uuid),
    step: Option<CardStep>,
) {
    let Some(step) = step else {
        return;
    };
    let event = CardEvent::build((card_id, member.person_id), step);
    if let Err(error) = get_repository(state).add_event(&event).await {
        tracing::warn!(%card_id, %error, "A step of a card was not saved.");
    }
}

#[utoipa::path(get, path = "/api/v1/projects/{id}/cards/{card}/events", tag = "Projects",
    security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Project ID"), ("card" = Uuid, Path, description = "Card ID")),
    responses((status = 200, body = [CardEvent], description = "The notes and the changes of a card, the oldest first"),
              (status = 404, description = "Not found")))]
pub async fn list_events(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path((id, card)): CardPath,
) -> ApiResult<Json<Vec<CardEvent>>> {
    find_project(&state, (&member, id)).await?;
    find_card(&state, (id, card)).await?;
    Ok(Json(get_repository(&state).list_events(card).await?))
}

#[utoipa::path(post, path = "/api/v1/projects/{id}/cards/{card}/events", tag = "Projects",
    security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Project ID"), ("card" = Uuid, Path, description = "Card ID")),
    request_body = NoteDraft,
    responses((status = 201, body = CardEvent), (status = 400, description = "Bad note"),
              (status = 404, description = "Not found")))]
pub async fn add_note(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path((id, card)): CardPath,
    ValidJson(body): ValidJson<NoteDraft>,
) -> ApiResult<(StatusCode, Json<CardEvent>)> {
    find_project(&state, (&member, id)).await?;
    let row = find_card(&state, (id, card)).await?;
    let event = CardEvent::build((card, member.person_id), CardStep::build_note(&body.text)?);
    if !get_repository(&state).add_event(&event).await? {
        let text = format!("A card has up to {MOST_EVENTS} notes and changes.");
        return Err(DomainError::InvalidInput(text).into());
    }
    save_note_news(&state, (&member, &row), &event).await;
    Ok((StatusCode::CREATED, Json(event)))
}

#[utoipa::path(delete, path = "/api/v1/projects/{id}/cards/{card}/events/{event}", tag = "Projects",
    security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Project ID"), ("card" = Uuid, Path, description = "Card ID"),
           ("event" = Uuid, Path, description = "Note ID")),
    responses((status = 204, description = "The note is gone"),
              (status = 404, description = "Not found, or the note of another person")))]
pub async fn delete_note(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path((id, card, event)): Path<(Uuid, Uuid, Uuid)>,
) -> ApiResult<StatusCode> {
    find_project(&state, (&member, id)).await?;
    find_card(&state, (id, card)).await?;
    let person_id = member.person_id.unwrap_or_default();
    let is_gone = get_repository(&state).delete_note((card, event), person_id);
    if !is_gone.await? {
        return Err(build_missing_error("note", event).into());
    }
    get_repository(&state).delete_note_news(event).await?;
    Ok(StatusCode::NO_CONTENT)
}
