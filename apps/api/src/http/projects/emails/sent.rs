use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use chrono::NaiveDate;
use kilat_core::domain::card_event::{CardStep, SentEmail};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::project::{Project, StatusType};
use kilat_core::domain::project_card::{CardChange, CardMove, ProjectCard};
use serde::Deserialize;
use serde_json::json;

use super::super::cards::{find_card, CardPath};
use super::super::events::{build_move, save_step};
use super::company::{build_bad, find_company, MISSING_EMAIL};
use super::get_repository;
use super::view::find_shown_email;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::valid_json::ValidJson;
use crate::http::AppState;

#[derive(Deserialize, utoipa::ToSchema)]
pub struct FollowDay {
    pub day: NaiveDate,
}

async fn save_card_day(
    state: &AppState,
    card: &ProjectCard,
    day: Option<NaiveDate>,
) -> Result<(), DomainError> {
    let mut change = serde_json::Map::new();
    change.insert("day".to_string(), json!(day));
    let repository = get_repository(state);
    repository.save_card(card.id, &CardChange(change)).await
}

async fn move_emailed(
    state: &AppState,
    member: &WorkspaceMember,
    (project, card): (&Project, &ProjectCard),
) -> Result<(), DomainError> {
    let status = project.find_status(card.status_id);
    if status.is_none_or(|status| status.status_type != StatusType::Waiting) {
        return Ok(());
    }
    let mut statuses = project.statuses.iter();
    let next = statuses.find(|status| status.is_fixed && status.status_type == StatusType::Active);
    let Some(next) = next else {
        return Ok(());
    };
    let turn = CardMove {
        card_id: card.id,
        status_id: next.id,
        place: 0,
    };
    if get_repository(state).move_card(project.id, turn).await? {
        let step = build_move(project, card, next.id);
        save_step(state, (member, card.id), step).await;
    }
    Ok(())
}

#[utoipa::path(post, path = "/api/v1/projects/{id}/cards/{card}/email/sent", tag = "Projects",
    security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Project ID"), ("card" = Uuid, Path, description = "Card ID")),
    request_body = FollowDay,
    responses((status = 200, body = ProjectCard, description = "The person sent the email. The card moves to Emailed"),
              (status = 400, description = "No email to send")))]
pub async fn save_sent(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(path): CardPath,
    ValidJson(body): ValidJson<FollowDay>,
) -> ApiResult<Json<ProjectCard>> {
    let (project, card) = find_company(&state, &member, path).await?;
    let email = find_shown_email(&state, &card).await?;
    let Some(email) = email.filter(|email| email.is_open() || email.sent_at.is_some()) else {
        return Ok(build_bad(MISSING_EMAIL)?);
    };
    let sent = get_repository(&state).save_sent((card.id, email.turn));
    if sent.await? {
        let step = CardStep::Emailed(SentEmail {
            turn: email.turn,
            address: email.address,
            words: email.words,
        });
        save_step(&state, (&member, card.id), Some(step)).await;
        move_emailed(&state, &member, (&project, &card)).await?;
        save_card_day(&state, &card, Some(body.day)).await?;
    }
    Ok(Json(find_card(&state, path).await?))
}

#[utoipa::path(post, path = "/api/v1/projects/{id}/cards/{card}/email/no", tag = "Projects",
    security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Project ID"), ("card" = Uuid, Path, description = "Card ID")),
    responses((status = 200, body = ProjectCard, description = "They said no. kilat writes no more emails for this address, in any project of the account")))]
pub async fn save_no(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(path): CardPath,
) -> ApiResult<Json<ProjectCard>> {
    let (_, card) = find_company(&state, &member, path).await?;
    let repository = get_repository(&state);
    let (workspace_id, address) = (member.workspace_id, card.fields.email.clone());
    let book = repository.load_address(workspace_id, &address).await?;
    if !book.has_no {
        repository.save_no(workspace_id, &card).await?;
        let step = CardStep::SaidNo { address };
        save_step(&state, (&member, card.id), Some(step)).await;
        save_card_day(&state, &card, None).await?;
    }
    Ok(Json(find_card(&state, path).await?))
}

#[derive(utoipa::OpenApi)]
#[openapi(paths(
    super::get_email,
    super::write_email,
    super::save_words,
    super::save_postal_address,
    save_sent,
    save_no
))]
pub struct EmailDoc;
