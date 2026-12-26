use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use kilat_core::domain::account::Person;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::mail_choice::MailKind;
use serde::{Deserialize, Serialize};

use super::access::load_signed_in;
use super::error::ApiResult;
use super::AppState;
use crate::add_body_rules;
use crate::http::body_rules::build_name_rule;
use zod_rs::prelude::*;

const OLD_KEY: &str = "This link does not work any more. Open Settings to choose your emails.";

#[derive(Serialize, utoipa::ToSchema)]
pub struct MailView {
    pub has_mail: bool,
    pub is_confirmed: bool,
    pub stopped: Vec<MailKind>,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct MailRequest {
    pub kind: MailKind,
    pub is_on: bool,
}

add_body_rules! {
    MailRequest => object().field("kind", build_name_rule()).field("is_on", boolean());
}

#[derive(Deserialize, utoipa::IntoParams)]
pub struct KeyQuery {
    pub kind: MailKind,
    pub key: String,
}

pub fn build_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/account/mails", get(get_mails).put(save_mails))
        .route("/mails/stop", post(stop_mail))
        .route("/mails/start", post(start_mail))
}

fn build_view(state: &AppState, person: &Person) -> MailView {
    MailView {
        has_mail: state.accounts.has_mail && state.marketing.posts.service.is_some(),
        is_confirmed: person.is_confirmed(),
        stopped: person.mails.stopped.clone(),
    }
}

#[utoipa::path(get, path = "/api/v1/account/mails", tag = "Account",
    responses((status = 200, body = MailView), (status = 401, description = "No session")))]
pub async fn get_mails(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> ApiResult<Json<MailView>> {
    let person = load_signed_in(&headers, &state).await?.person;
    Ok(Json(build_view(&state, &person)))
}

#[utoipa::path(put, path = "/api/v1/account/mails", tag = "Account", request_body = MailRequest,
    responses((status = 200, body = MailView), (status = 401, description = "No session")))]
pub async fn save_mails(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    ValidJson(body): ValidJson<MailRequest>,
) -> ApiResult<Json<MailView>> {
    let person = load_signed_in(&headers, &state).await?.person;
    let mails = &state.accounts.mails;
    mails
        .save_mail_choice(person.id, (body.kind, body.is_on))
        .await?;
    let person = mails.find_mail_person(person.id).await?.unwrap_or(person);
    Ok(Json(build_view(&state, &person)))
}

async fn save_key_choice(state: &AppState, query: &KeyQuery, is_on: bool) -> ApiResult<StatusCode> {
    let mails = &state.accounts.mails;
    let found = mails.find_key_person(&query.key).await?;
    let person = found.ok_or_else(|| DomainError::InvalidInput(OLD_KEY.to_string()))?;
    mails
        .save_mail_choice(person.id, (query.kind, is_on))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path = "/api/v1/mails/stop", tag = "Account", params(KeyQuery),
    responses((status = 204, description = "kilat does not send this email any more"),
              (status = 400, description = "The key is not known")))]
pub async fn stop_mail(
    State(state): State<Arc<AppState>>,
    Query(query): Query<KeyQuery>,
) -> ApiResult<StatusCode> {
    save_key_choice(&state, &query, false).await
}

#[utoipa::path(post, path = "/api/v1/mails/start", tag = "Account", params(KeyQuery),
    responses((status = 204, description = "kilat sends this email again"),
              (status = 400, description = "The key is not known")))]
pub async fn start_mail(
    State(state): State<Arc<AppState>>,
    Query(query): Query<KeyQuery>,
) -> ApiResult<StatusCode> {
    save_key_choice(&state, &query, true).await
}
