use std::sync::Arc;

use axum::extract::{Query, State};
use axum::http::StatusCode;
use chrono::Utc;
use kilat_core::application::stop_mail::StopNews;
use kilat_core::domain::account::Person;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::mail_choice::MailKind;
use kilat_core::domain::yes_guest::LinkReader;
use kilat_core::domain::yes_rule::YesRule;
use uuid::Uuid;

use super::super::super::post_letters::build_letter;
use super::super::readers::{create_link, list_asked_posts};
use super::super::rule::load_yes_rule;
use super::{find_link, CodeQuery};
use crate::http::error::ApiResult;
use crate::http::AppState;
use kilat_core::domain::team::find_owner;

async fn send_stop_news(
    state: &AppState,
    (workspace_id, guest): (Uuid, &str),
) -> Result<(), DomainError> {
    let now = Utc::now();
    let people = state.accounts.service.list_team(workspace_id).await?;
    let Some(owner) = find_owner(&people) else {
        return Ok(());
    };
    let found = state.accounts.mails.find_mail_person(owner.id).await?;
    let Some(person) = found.filter(Person::is_confirmed) else {
        return Ok(());
    };
    let brand = state.marketing.brands.find_brand(workspace_id).await?;
    let letter = build_letter(state, (&person, brand), MailKind::Due).await?;
    let reader = (workspace_id, LinkReader::Owner(owner.id));
    let code = create_link(state, reader, (&owner.email, now)).await?;
    let service = &state.accounts.service;
    let news = StopNews {
        guest,
        post_count: list_asked_posts(state, workspace_id).await?.len(),
        link: &service.build_page_link(&format!("/yes?code={code}")),
    };
    let mail = letter.build_stop_mail(&news);
    service.send_mail(&mail).await
}

async fn save_stop(state: &AppState, code: &str, is_stopped: bool) -> ApiResult<StatusCode> {
    let link = find_link(state, code).await?;
    let Some(id) = link.guest_id else {
        return Ok(StatusCode::NO_CONTENT);
    };
    let old = load_yes_rule(state, link.workspace_id).await?;
    let guests = &state.accounts.guests;
    guests.save_guest_stop(id, is_stopped).await?;
    let rule = load_yes_rule(state, link.workspace_id).await?;
    if old == YesRule::Guest && rule != old {
        let sent = send_stop_news(state, (link.workspace_id, &link.email)).await;
        if let Err(error) = sent {
            tracing::error!(%id, %error, "The owner did not get the email about a stop.");
        }
    }
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path = "/api/v1/yes/stop", tag = "Posts", params(CodeQuery),
    responses((status = 204, description = "This person gets no more emails about posts. The owner gets an email when no other person says yes"),
              (status = 404)))]
pub async fn stop_link(
    State(state): State<Arc<AppState>>,
    Query(query): Query<CodeQuery>,
) -> ApiResult<StatusCode> {
    save_stop(&state, &query.code, true).await
}

#[utoipa::path(post, path = "/api/v1/yes/start", tag = "Posts", params(CodeQuery),
    responses((status = 204, description = "This person gets the emails again"), (status = 404)))]
pub async fn start_link(
    State(state): State<Arc<AppState>>,
    Query(query): Query<CodeQuery>,
) -> ApiResult<StatusCode> {
    save_stop(&state, &query.code, false).await
}
