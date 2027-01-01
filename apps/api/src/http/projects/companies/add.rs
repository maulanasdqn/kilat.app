use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use kilat_core::domain::card_event::{CardEvent, CardStep};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::project::{Project, ProjectStatus};
use kilat_core::domain::project_card::{CardFields, ProjectCard};
use serde::Deserialize;
use uuid::Uuid;

use super::super::cards::save_new_card;
use super::super::{find_project, get_repository};
use super::{build_key, find_shop, load_facts};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::valid_json::ValidJson;
use crate::http::AppState;

const SALES_ONLY: &str = "Select an open sales project.";

#[derive(Deserialize, utoipa::ToSchema)]
pub struct CompanyDraft {
    pub project_id: Uuid,
    pub title: String,
    pub website: String,
    pub email: String,
}

pub(super) fn find_start(project: &Project) -> Result<&ProjectStatus, DomainError> {
    let status = project.find_first_status();
    let status = status.filter(|_| project.is_open_sales());
    status.ok_or_else(|| DomainError::InvalidInput(SALES_ONLY.to_string()))
}

async fn save_facts(
    state: &AppState,
    (member, card_id): (&WorkspaceMember, Uuid),
    note: Option<String>,
) {
    let Some(text) = note else {
        return;
    };
    let event = CardEvent::build((card_id, member.person_id), CardStep::Note { text });
    if let Err(error) = get_repository(state).add_event(&event).await {
        tracing::warn!(%card_id, %error, "The first note of a card was not saved.");
    }
}

#[utoipa::path(post, path = "/api/v1/shops/{id}/sales", tag = "Projects",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Shop ID")),
    request_body = CompanyDraft,
    responses((status = 201, body = ProjectCard, description = "The company is in the project. kilat sends nothing"),
              (status = 200, body = ProjectCard, description = "The project had this company before"),
              (status = 400, description = "Bad name, website or email address"),
              (status = 404, description = "Not found")))]
pub async fn add_company(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(body): ValidJson<CompanyDraft>,
) -> ApiResult<(StatusCode, Json<ProjectCard>)> {
    let (reader, shop) = find_shop(&state, &member, id).await?;
    let project = find_project(&state, (&member, body.project_id)).await?;
    let status = find_start(&project)?;
    let key = build_key(&shop);
    let known = get_repository(&state).list_company_cards(member.workspace_id, &key);
    let mut known = known.await?.into_iter();
    if let Some(card) = known.find(|card| card.project_id == project.id) {
        return Ok((StatusCode::OK, Json(card.build_shown())));
    }
    let facts = load_facts(&state, (reader, &shop)).await?;
    let fields = CardFields {
        title: body.title,
        email: body.email,
        website: Some(body.website),
        shop_id: Some(shop.id),
        ..CardFields::default()
    };
    let source = ((status, None), &fields);
    let card = save_new_card(&state, (&member, &project), source).await?;
    save_facts(&state, (&member, card.id), facts.build_note()).await;
    Ok((StatusCode::CREATED, Json(card.build_shown())))
}
