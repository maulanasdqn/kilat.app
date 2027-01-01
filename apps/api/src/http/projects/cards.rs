use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use kilat_core::domain::card_event::CardStep;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::project::{Project, ProjectStatus};
use kilat_core::domain::project_card::{
    CardChange, CardFields, CardMove, CardSpot, ProjectCard, MOST_CARDS,
};
use serde::Deserialize;
use uuid::Uuid;

use super::events::{build_move, save_step};
use super::news::save_person_news;
use super::smaller::validate_main;
use super::{find_project, get_repository, list_people};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::marketing::build_missing_error;
use crate::http::valid_json::ValidJson;
use crate::http::AppState;

#[derive(Deserialize, utoipa::ToSchema)]
pub struct CardStart {
    pub status_id: Uuid,
    #[serde(default)]
    pub main_id: Option<Uuid>,
    #[serde(flatten)]
    pub fields: CardFields,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct CardPlace {
    pub status_id: Uuid,
    pub place: usize,
}

pub(super) type CardPath = Path<(Uuid, Uuid)>;

pub fn build_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/projects/{id}/cards", post(add_card))
        .route(
            "/projects/{id}/cards/{card}",
            get(get_card).put(update_card).delete(delete_card),
        )
        .route("/projects/{id}/cards/{card}/place", put(move_card))
        .merge(super::companies::build_routes())
}

pub(super) async fn find_card(
    state: &AppState,
    (project_id, id): (Uuid, Uuid),
) -> ApiResult<ProjectCard> {
    let found = get_repository(state).find_card(project_id, id).await?;
    found.ok_or_else(|| build_missing_error("card", id).into())
}

pub(super) async fn build_clean(
    state: &AppState,
    (member, project): (&WorkspaceMember, &Project),
    fields: &CardFields,
) -> Result<CardFields, DomainError> {
    let people = match fields.person_id {
        Some(_) => list_people(state, member.workspace_id).await?,
        None => Vec::new(),
    };
    let people: Vec<Uuid> = people.iter().map(|person| person.id).collect();
    fields.build_clean(project, &people)
}

pub(super) async fn save_new_card(
    state: &AppState,
    (member, project): (&WorkspaceMember, &Project),
    ((status, main_id), fields): ((&ProjectStatus, Option<Uuid>), &CardFields),
) -> Result<ProjectCard, DomainError> {
    let fields = build_clean(state, (member, project), fields).await?;
    let spot = CardSpot {
        main_id,
        ..CardSpot::build((project.id, status.id))
    };
    let card = get_repository(state).create_card(spot, &fields);
    let card = card.await?.ok_or_else(|| {
        DomainError::InvalidInput(format!("A project has up to {MOST_CARDS} cards."))
    })?;
    let step = CardStep::Added {
        status: status.name.clone(),
    };
    save_step(state, (member, card.id), Some(step)).await;
    save_person_news(state, (member, &card), None).await;
    Ok(card)
}

#[utoipa::path(post, path = "/api/v1/projects/{id}/cards", tag = "Projects",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Project ID")),
    request_body = CardStart,
    responses((status = 201, body = ProjectCard), (status = 400, description = "Bad card, or a full project"),
              (status = 404, description = "Not found")))]
pub async fn add_card(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(body): ValidJson<CardStart>,
) -> ApiResult<(StatusCode, Json<ProjectCard>)> {
    let project = find_project(&state, (&member, id)).await?;
    let Some(status) = project.find_status(body.status_id) else {
        return Err(build_missing_error("status", body.status_id).into());
    };
    if let Some(main_id) = body.main_id {
        validate_main(&state, (&project, main_id)).await?;
    }
    let turn = (status, body.main_id);
    let card = save_new_card(&state, (&member, &project), (turn, &body.fields)).await?;
    Ok((StatusCode::CREATED, Json(card.build_shown())))
}

#[utoipa::path(get, path = "/api/v1/projects/{id}/cards/{card}", tag = "Projects",
    security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Project ID"), ("card" = Uuid, Path, description = "Card ID")),
    responses((status = 200, body = ProjectCard), (status = 404, description = "Not found")))]
pub async fn get_card(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path((id, card)): CardPath,
) -> ApiResult<Json<ProjectCard>> {
    find_project(&state, (&member, id)).await?;
    Ok(Json(find_card(&state, (id, card)).await?.build_shown()))
}

#[utoipa::path(put, path = "/api/v1/projects/{id}/cards/{card}", tag = "Projects",
    security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Project ID"), ("card" = Uuid, Path, description = "Card ID")),
    request_body = CardFields,
    responses((status = 200, body = ProjectCard, description = "Only the fields of the request changed"),
              (status = 400, description = "Bad card"), (status = 404, description = "Not found")))]
pub async fn update_card(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path((id, card)): CardPath,
    ValidJson(change): ValidJson<CardChange>,
) -> ApiResult<Json<ProjectCard>> {
    let project = find_project(&state, (&member, id)).await?;
    let old = find_card(&state, (id, card)).await?;
    let fields = old.fields.build_changed(&change)?;
    let fields = build_clean(&state, (&member, &project), &fields).await?;
    let change = fields.build_change(&change);
    get_repository(&state).save_card(card, &change).await?;
    let step = CardStep::build_change(&old.fields, &fields);
    save_step(&state, (&member, card), step).await;
    let old_id = old.fields.person_id;
    let card = ProjectCard { fields, ..old };
    save_person_news(&state, (&member, &card), old_id).await;
    Ok(Json(card.build_shown()))
}

#[utoipa::path(put, path = "/api/v1/projects/{id}/cards/{card}/place", tag = "Projects",
    security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Project ID"), ("card" = Uuid, Path, description = "Card ID")),
    request_body = CardPlace,
    responses((status = 200, body = ProjectCard), (status = 404, description = "Not found")))]
pub async fn move_card(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path((id, card)): CardPath,
    ValidJson(body): ValidJson<CardPlace>,
) -> ApiResult<Json<ProjectCard>> {
    let project = find_project(&state, (&member, id)).await?;
    let old = find_card(&state, (id, card)).await?;
    let turn = CardMove {
        card_id: card,
        status_id: body.status_id,
        place: body.place,
    };
    let has_status = project.find_status(body.status_id).is_some();
    if !has_status || !get_repository(&state).move_card(id, turn).await? {
        return Err(build_missing_error("card", card).into());
    }
    let step = build_move(&project, &old, body.status_id);
    save_step(&state, (&member, card), step).await;
    Ok(Json(find_card(&state, (id, card)).await?.build_shown()))
}

#[utoipa::path(delete, path = "/api/v1/projects/{id}/cards/{card}", tag = "Projects",
    security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Project ID"), ("card" = Uuid, Path, description = "Card ID")),
    responses((status = 204, description = "The card and its smaller issues are gone")))]
pub async fn delete_card(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path((id, card)): CardPath,
) -> ApiResult<StatusCode> {
    find_project(&state, (&member, id)).await?;
    get_repository(&state).delete_card(id, card).await?;
    Ok(StatusCode::NO_CONTENT)
}
