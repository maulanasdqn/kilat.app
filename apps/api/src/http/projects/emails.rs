mod company;
pub mod list;
pub mod sent;
pub mod view;
mod writing;

use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use chrono::Utc;
use chrono_tz::Tz;
use kilat_core::domain::card_email::{CardEmail, MOST_EMAILS};
use kilat_core::domain::credit::WorkKind;
use kilat_core::domain::email_words::{read_postal_address, EmailWords};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::next_email::find_next_turn;
use serde::Deserialize;

use super::cards::CardPath;
use super::{get_repository, list_people};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::marketing::credits::save_work_end;
use crate::http::marketing::post_plans::load_shown_zone;
use crate::http::marketing::post_setup::take_work_slot;
use crate::http::marketing::post_waiting::WaitingQuery;
use crate::http::valid_json::ValidJson;
use crate::http::AppState;
use company::{
    build_bad, find_company, validate_company, validate_start, EARLY_EMAIL, LAST_EMAIL, LAST_WRITE,
    MISSING_EMAIL,
};
use view::{find_shown_email, load_desk, Company, EmailDesk};
use writing::{start_email_work, EmailWork};

#[derive(Deserialize, utoipa::ToSchema)]
pub struct EmailWish {
    #[serde(default)]
    pub is_in_us: bool,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct PostalAddress {
    pub address: String,
}

pub fn build_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/brand/postal-address", put(save_postal_address))
        .route(
            "/projects/{id}/cards/{card}/email",
            get(get_email).post(write_email).put(save_words),
        )
        .route(
            "/projects/{id}/cards/{card}/email/sent",
            post(sent::save_sent),
        )
        .route("/projects/{id}/emails", get(list::get_emails))
        .route("/projects/{id}/cards/{card}/email/no", post(sent::save_no))
}

async fn build_next_email(
    state: &AppState,
    (member, zone): (&WorkspaceMember, Tz),
    (project, card): Company<'_>,
) -> Result<CardEmail, DomainError> {
    let Some(old) = find_shown_email(state, card).await? else {
        return Ok(CardEmail::build((card, member.person_id), 1));
    };
    if old.sent_at.is_none() && !old.can_write_again() {
        return build_bad(LAST_WRITE);
    }
    if old.sent_at.is_none() {
        return Ok(old.build_again(member.person_id));
    }
    let today = Utc::now().with_timezone(&zone).date_naive();
    match find_next_turn((project, card), Some(&old), today) {
        Some(_) => Ok(old.build_next(member.person_id)),
        None if old.turn >= MOST_EMAILS => build_bad(LAST_EMAIL),
        None => build_bad(EARLY_EMAIL),
    }
}

async fn build_answer(
    state: &AppState,
    member: &WorkspaceMember,
    source: (Company<'_>, Tz),
) -> ApiResult<Json<EmailDesk>> {
    Ok(Json(load_desk(state, member, source).await?))
}

#[utoipa::path(get, path = "/api/v1/projects/{id}/cards/{card}/email", tag = "Projects",
    security(("api_key" = [])), params(WaitingQuery,
        ("id" = Uuid, Path, description = "Project ID"), ("card" = Uuid, Path, description = "Card ID")),
    responses((status = 200, body = EmailDesk, description = "The email to this company. kilat never sends it"),
              (status = 404, description = "Not found")))]
pub async fn get_email(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(path): CardPath,
    Query(query): Query<WaitingQuery>,
) -> ApiResult<Json<EmailDesk>> {
    let (project, card) = find_company(&state, &member, path).await?;
    let zone = load_shown_zone(&state, &member, query.time_zone).await?;
    build_answer(&state, &member, ((&project, &card), zone)).await
}

#[utoipa::path(post, path = "/api/v1/projects/{id}/cards/{card}/email", tag = "Projects",
    security(("api_key" = [])), params(WaitingQuery,
        ("id" = Uuid, Path, description = "Project ID"), ("card" = Uuid, Path, description = "Card ID")),
    request_body = EmailWish,
    responses((status = 202, body = EmailDesk, description = "kilat reads the website and writes the email. A person sends it"),
              (status = 400, description = "No address, a no, or a company that is not in the US"),
              (status = 402, description = "Not enough credits, or 20 first emails in one day"),
              (status = 503, description = "kilat does not write emails yet")))]
pub async fn write_email(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(path): CardPath,
    Query(query): Query<WaitingQuery>,
    ValidJson(wish): ValidJson<EmailWish>,
) -> ApiResult<(StatusCode, Json<EmailDesk>)> {
    let (project, card) = find_company(&state, &member, path).await?;
    let zone = load_shown_zone(&state, &member, query.time_zone).await?;
    let email = build_next_email(&state, (&member, zone), (&project, &card)).await?;
    validate_company(&state, (&member, &card), email.turn).await?;
    let email = CardEmail {
        is_in_us: email.is_in_us || wish.is_in_us,
        ..email
    };
    let reader = member.build_reader()?;
    let use_id = match email.writes {
        0 => take_work_slot(&state, &member, WorkKind::Email).await?,
        _ => None,
    };
    let started = get_repository(&state).start_email(member.workspace_id, &email);
    let is_new = started.await.and_then(validate_start);
    if !is_new.as_ref().is_ok_and(|is_new| *is_new) {
        save_work_end(&state, (use_id, false)).await;
    }
    if is_new? {
        let company = card.fields.title.clone();
        let work = EmailWork {
            email,
            company,
            use_id,
        };
        start_email_work(&state, reader, work);
    }
    let answer = build_answer(&state, &member, ((&project, &card), zone)).await?;
    Ok((StatusCode::ACCEPTED, answer))
}

#[utoipa::path(put, path = "/api/v1/projects/{id}/cards/{card}/email", tag = "Projects",
    security(("api_key" = [])), params(WaitingQuery,
        ("id" = Uuid, Path, description = "Project ID"), ("card" = Uuid, Path, description = "Card ID")),
    request_body = EmailWords,
    responses((status = 200, body = EmailDesk, description = "Your words are saved"),
              (status = 400, description = "Bad words, or no email to change")))]
pub async fn save_words(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(path): CardPath,
    Query(query): Query<WaitingQuery>,
    ValidJson(words): ValidJson<EmailWords>,
) -> ApiResult<Json<EmailDesk>> {
    let (project, card) = find_company(&state, &member, path).await?;
    let zone = load_shown_zone(&state, &member, query.time_zone).await?;
    let email = find_shown_email(&state, &card).await?;
    let Some(email) = email.filter(CardEmail::is_open) else {
        return Ok(build_bad(MISSING_EMAIL)?);
    };
    let changed = CardEmail {
        words: words.build_own()?,
        problem: None,
        ..email
    };
    get_repository(&state).save_email(&changed).await?;
    build_answer(&state, &member, ((&project, &card), zone)).await
}

#[utoipa::path(put, path = "/api/v1/brand/postal-address", tag = "Brand",
    security(("api_key" = [])), request_body = PostalAddress,
    responses((status = 204, description = "Each email to a company ends with this address"),
              (status = 400, description = "The address is not whole")))]
pub async fn save_postal_address(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<PostalAddress>,
) -> ApiResult<StatusCode> {
    let address = read_postal_address(&body.address)?;
    let repository = get_repository(&state);
    repository
        .save_postal_address(member.workspace_id, &address)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
