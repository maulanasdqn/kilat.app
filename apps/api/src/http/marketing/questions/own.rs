use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use chrono::Duration;
use kilat_core::domain::buyer_question::{BuyerQuestion, LookState};
use kilat_core::domain::credit::WorkKind;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::left_out::find_left_out;
use kilat_core::domain::own_question::OwnTopic;
use kilat_core::domain::source_search::build_search_word;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::load_question;
use super::looks::{has_due_look, take_own_slot, try_take_look};
use super::topics::load_topic_views;
use crate::add_request_schema;
use crate::http::access::{CatalogReader, WorkspaceMember};
use crate::http::error::ApiResult;
use crate::http::marketing::credits::{find_credits, save_work_end};
use crate::http::marketing::write_stop::{find_write_stop, WriteStop};
use crate::http::AppState;
use zod_rs::prelude::*;

const HOLD_MINUTES: i64 = 10;
const EMAIL_FIRST: &str = "Confirm your email first. Then we look for it.";

#[derive(Debug, Deserialize, utoipa::ToSchema, ZodSchema)]
pub struct LookRequest {
    #[zod(max_length(5000))]
    pub text: String,
}

add_request_schema!(LookRequest);

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct OwnLook {
    pub text: String,
    pub state: LookState,
    pub videos: usize,
    pub questions: usize,
}

async fn take_look_credits(
    state: &AppState,
    member: &WorkspaceMember,
) -> Result<Option<Uuid>, DomainError> {
    let Some(credits) = find_credits(state, member) else {
        return Ok(None);
    };
    let plan = credits.load_view(member.workspace_id).await?;
    let needs_email = state.accounts.has_mail && !member.is_confirmed;
    if find_write_stop(&plan, needs_email) == Some(WriteStop::Email) {
        return Err(DomainError::QuotaExceeded(EMAIL_FIRST.to_string()));
    }
    let wanted = (WorkKind::Look, Duration::minutes(HOLD_MINUTES));
    let use_id = credits.take_credits(member.workspace_id, wanted).await?;
    Ok(Some(use_id))
}

async fn run_own_look(state: Arc<AppState>, (own, use_id): (OwnTopic, Option<Uuid>)) {
    let Ok(service) = state.marketing.questions.find_service() else {
        return;
    };
    if let Err(error) = service.run_own_look(&own).await {
        tracing::error!(%error, "A look for an own question was not saved.");
    }
    let looks = service.questions.list_looks(&[own.topic]).await;
    let is_found = looks.is_ok_and(|looks| looks.iter().any(|look| look.state == LookState::Found));
    save_work_end(&state, (use_id, is_found)).await;
}

#[utoipa::path(post, path = "/api/v1/questions/looks", tag = "Marketing", security(("api_key" = [])),
    request_body = LookRequest,
    responses((status = 202, description = "kilat looks for this question. The credits come back when it finds nothing"),
              (status = 400), (status = 402), (status = 429),
              (status = 503, description = "The server has no source of questions")))]
pub async fn start_own_look(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<LookRequest>,
) -> ApiResult<StatusCode> {
    let service = state.marketing.questions.find_service()?;
    let workspace_id = member.workspace_id;
    let brand = state.marketing.brands.find_watched(workspace_id).await?;
    let own = OwnTopic::build(
        &body.text,
        (brand.countries.first(), &brand.list_question_topics()),
    )?;
    if !has_due_look(&state, &own.topic).await? {
        service.own.save_topic(workspace_id, &own).await?;
        return Ok(StatusCode::ACCEPTED);
    }
    if !take_own_slot(&state, workspace_id).await? {
        return Err(DomainError::TooManyTries.into());
    }
    let use_id = take_look_credits(&state, &member).await?;
    let daily = state.marketing.questions.daily_looks;
    let is_taken = try_take_look(&state, &own.topic, daily).await;
    if !matches!(is_taken, Ok(true)) {
        save_work_end(&state, (use_id, false)).await;
    }
    let is_taken = is_taken?;
    service.own.save_topic(workspace_id, &own).await?;
    if is_taken {
        tokio::spawn(run_own_look(state.clone(), (own, use_id)));
    }
    Ok(StatusCode::ACCEPTED)
}

pub async fn load_own_looks(
    state: &AppState,
    (topics, found): (&[OwnTopic], &[BuyerQuestion]),
) -> Result<(Vec<OwnLook>, bool), DomainError> {
    let service = state.marketing.questions.find_service()?;
    let words: Vec<_> = topics.iter().map(|own| own.topic.clone()).collect();
    let (views, is_looking) = load_topic_views(service, (&words, found)).await?;
    let looks = topics.iter().filter_map(|own| {
        let is_own = |word: &str, country: &str| {
            (word, country) == (own.topic.word.as_str(), own.topic.country.as_str())
        };
        let view = views
            .iter()
            .find(|view| is_own(&view.word, &view.country))?;
        Some(OwnLook {
            text: own.text.clone(),
            state: view.state,
            videos: view.videos,
            questions: view.questions,
        })
    });
    Ok((looks.collect(), is_looking))
}

pub async fn remove_hidden(
    state: &AppState,
    (workspace_id, found): (Uuid, &mut Vec<BuyerQuestion>),
) -> Result<(), DomainError> {
    let service = state.marketing.questions.find_service()?;
    let hidden = service.own.list_hidden(workspace_id).await?;
    let brand = state.marketing.brands.find_brand(workspace_id).await?;
    let left_out = &brand.details.left_out;
    found.retain(|question| {
        let is_open = find_left_out(&question.text, left_out).is_empty();
        is_open && !hidden.contains(&build_search_word(&question.text))
    });
    Ok(())
}

#[utoipa::path(post, path = "/api/v1/questions/{id}/hidden", tag = "Marketing", security(("api_key" = [])),
    responses((status = 204, description = "This brand does not see the question again"), (status = 404)))]
pub async fn hide_question(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    let question = load_question(&state, id).await?;
    let own = &state.marketing.questions.find_service()?.own;
    own.hide_text(reader.0.workspace_id, &question.text).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(delete, path = "/api/v1/questions/{id}/hidden", tag = "Marketing", security(("api_key" = [])),
    responses((status = 204, description = "This brand sees the question again"), (status = 404)))]
pub async fn show_question(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    let question = load_question(&state, id).await?;
    let own = &state.marketing.questions.find_service()?.own;
    own.show_text(reader.0.workspace_id, &question.text).await?;
    Ok(StatusCode::NO_CONTENT)
}
