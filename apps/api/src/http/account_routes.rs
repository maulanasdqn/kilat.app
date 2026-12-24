use std::sync::Arc;

use axum::extract::State;
use axum::http::header::SET_COOKIE;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use kilat_core::application::account_service::OpenSession;
use kilat_core::domain::account::{Credentials, EmailLinkKind, Person};
use serde::{Deserialize, Serialize};

use super::access::{load_signed_in, WorkspaceMember};
use super::error::ApiResult;
use super::marketing::follow_wishes::{start_wishes, WishResult};
use super::session_cookie::{
    build_empty_cookie, build_new_cookie, build_session_cookie, find_session_token,
};
use super::AppState;

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct PersonResponse {
    pub email: String,
    pub is_confirmed: bool,
    pub is_team: bool,
    pub can_write: bool,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct EmailRequest {
    pub email: String,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct LinkRequest {
    pub token: String,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct NewPasswordRequest {
    pub token: String,
    pub password: String,
}

pub fn build_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/account", get(get_account).post(create_account))
        .route(
            "/account/session",
            post(create_session).delete(delete_session),
        )
        .route("/account/reset", post(create_reset))
        .route("/account/password", post(save_password))
        .route("/account/email", post(update_email))
        .route("/account/confirmation", post(save_confirmation))
        .route("/account/confirmation/email", post(send_confirmation))
}

fn build_person(state: &AppState, person: &Person) -> PersonResponse {
    PersonResponse {
        email: person.email.clone(),
        is_confirmed: person.is_confirmed(),
        is_team: state.accounts.is_team(person),
        can_write: state.marketing.posts.service.is_some(),
    }
}

fn build_session_answer(state: &AppState, opened: &OpenSession, status: StatusCode) -> Response {
    let cookie = build_session_cookie(&opened.token);
    let body = Json(build_person(state, &opened.person));
    (status, [(SET_COOKIE, cookie)], body).into_response()
}

#[utoipa::path(post, path = "/api/v1/account", tag = "Account", request_body = Credentials,
    responses((status = 201, body = PersonResponse), (status = 409, description = "The email has an account")))]
pub async fn create_account(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(body): Json<Credentials>,
) -> ApiResult<Response> {
    state.accounts.validate_open()?;
    state.accounts.take_try(&headers, &body.email)?;
    let opened = state.accounts.service.create_account(&body).await?;
    Ok(build_session_answer(&state, &opened, StatusCode::CREATED))
}

#[utoipa::path(get, path = "/api/v1/account", tag = "Account",
    responses((status = 200, body = PersonResponse), (status = 401, description = "No session")))]
pub async fn get_account(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> ApiResult<impl IntoResponse> {
    let person = load_signed_in(&headers, &state).await?.person;
    let cookie = build_new_cookie(&headers, &state.accounts.service).await;
    Ok((cookie, Json(build_person(&state, &person))))
}

#[utoipa::path(post, path = "/api/v1/account/session", tag = "Account", request_body = Credentials,
    responses((status = 200, body = PersonResponse), (status = 401, description = "No match")))]
pub async fn create_session(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(body): Json<Credentials>,
) -> ApiResult<Response> {
    state.accounts.take_try(&headers, &body.email)?;
    let opened = state.accounts.service.open_session(&body).await?;
    Ok(build_session_answer(&state, &opened, StatusCode::OK))
}

#[utoipa::path(delete, path = "/api/v1/account/session", tag = "Account",
    responses((status = 204, description = "The session ended")))]
pub async fn delete_session(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> ApiResult<Response> {
    if let Some(token) = find_session_token(&headers) {
        state.accounts.service.delete_session(&token).await?;
    }
    Ok((StatusCode::NO_CONTENT, [(SET_COOKIE, build_empty_cookie())]).into_response())
}

#[utoipa::path(post, path = "/api/v1/account/reset", tag = "Account", request_body = EmailRequest,
    responses((status = 202, description = "A link is on its way if the email has an account")))]
pub async fn create_reset(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(body): Json<EmailRequest>,
) -> ApiResult<StatusCode> {
    state.accounts.take_try(&headers, &body.email)?;
    let service = state.accounts.service.clone();
    tokio::spawn(async move {
        if let Err(err) = service.send_reset(&body.email).await {
            tracing::warn!(error = %err, "Did not send the reset email.");
        }
    });
    Ok(StatusCode::ACCEPTED)
}

#[utoipa::path(post, path = "/api/v1/account/password", tag = "Account",
    request_body = NewPasswordRequest, responses((status = 204, description = "Saved the password"),
    (status = 400, description = "Old link or short password")))]
pub async fn save_password(
    State(state): State<Arc<AppState>>,
    Json(body): Json<NewPasswordRequest>,
) -> ApiResult<Response> {
    let service = &state.accounts.service;
    let saved = service.save_new_password(&body.token, &body.password);
    saved.await?;
    Ok((StatusCode::NO_CONTENT, [(SET_COOKIE, build_empty_cookie())]).into_response())
}

#[utoipa::path(post, path = "/api/v1/account/confirmation", tag = "Account",
    request_body = LinkRequest,
    responses((status = 200, body = WishResult, description = "Confirmed the email. kilat follows the shops that waited"),
    (status = 400, description = "Old link")))]
pub async fn save_confirmation(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(body): Json<LinkRequest>,
) -> ApiResult<Json<WishResult>> {
    let person = load_signed_in(&headers, &state).await?.person;
    let service = &state.accounts.service;
    service.accept_email(person.id, &body.token).await?;
    let Ok(reader) = member.build_reader() else {
        return Ok(Json(WishResult::default()));
    };
    Ok(Json(start_wishes(&state, reader).await))
}

#[utoipa::path(post, path = "/api/v1/account/email", tag = "Account", request_body = EmailRequest,
    responses((status = 200, body = PersonResponse, description = "Saved the email and sent a link to it"),
              (status = 400, description = "The old email is confirmed, or the new one is not an email"),
              (status = 409, description = "The email has an account")))]
pub async fn update_email(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(body): Json<EmailRequest>,
) -> ApiResult<Json<PersonResponse>> {
    let person = load_signed_in(&headers, &state).await?.person;
    state.accounts.take_try(&headers, &person.email)?;
    let service = &state.accounts.service;
    let saved = service.update_email(&person, &body.email).await?;
    Ok(Json(build_person(&state, &saved)))
}

#[utoipa::path(post, path = "/api/v1/account/confirmation/email", tag = "Account",
    responses((status = 202, description = "Sent the link again")))]
pub async fn send_confirmation(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> ApiResult<StatusCode> {
    let person = load_signed_in(&headers, &state).await?.person;
    if !person.is_confirmed() {
        state.accounts.take_try(&headers, &person.email)?;
        let kind = EmailLinkKind::Confirm;
        state.accounts.service.send_link(&person, kind).await?;
    }
    Ok(StatusCode::ACCEPTED)
}
