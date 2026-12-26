use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::State;
use axum::http::header::SET_COOKIE;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use kilat_core::application::account_service::OpenSession;
use kilat_core::domain::account::{Credentials, EmailLinkKind};
use kilat_core::domain::error::DomainError;

use super::access::{load_signed_in, WorkspaceMember};
use super::account_requests::{EmailRequest, LinkRequest, LogInRequest, NewPasswordRequest};
use super::device_routes::save_new_device;
use super::error::ApiResult;
use super::free_brand::open_free_brand;
use super::left_account::build_left_answer;
use super::marketing::follow_wishes::{start_wishes, WishResult};
use super::person_answer::{build_person, PersonResponse};
use super::session_cookie::{
    build_empty_cookie, build_new_cookie, build_session_cookie, find_session_token,
};
use super::AppState;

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

pub async fn build_session_answer(
    state: &AppState,
    opened: &OpenSession,
    status: StatusCode,
) -> ApiResult<Response> {
    let service = &state.accounts.service;
    let found = service.find_session(&opened.token).await?;
    let signed_in = found.ok_or(DomainError::Unauthorized)?;
    let (signed_in, _) = open_free_brand(state, Some(&opened.token), signed_in).await?;
    let body = Json(build_person(state, &signed_in).await);
    let cookie = build_session_cookie(&opened.token);
    Ok((status, [(SET_COOKIE, cookie)], body).into_response())
}

#[utoipa::path(post, path = "/api/v1/account", tag = "Account", request_body = Credentials,
    responses((status = 201, body = PersonResponse), (status = 409, description = "The email has an account")))]
pub async fn create_account(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    ValidJson(body): ValidJson<Credentials>,
) -> ApiResult<Response> {
    state.accounts.validate_open()?;
    state.accounts.take_try(&headers, &body.email)?;
    let opened = state.accounts.service.create_account(&body).await?;
    save_new_device(&state, &headers, &opened.token).await;
    build_session_answer(&state, &opened, StatusCode::CREATED).await
}

#[utoipa::path(get, path = "/api/v1/account", tag = "Account",
    responses((status = 200, body = PersonResponse), (status = 401, description = "No session")))]
pub async fn get_account(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> ApiResult<impl IntoResponse> {
    let signed_in = load_signed_in(&headers, &state).await?;
    let cookie = build_new_cookie(&headers, &state.accounts.service).await;
    let token = find_session_token(&headers);
    if let Some(token) = &token {
        save_new_device(&state, &headers, token).await;
    }
    let (signed_in, has_new_brand) = open_free_brand(&state, token.as_deref(), signed_in).await?;
    let mut person = build_person(&state, &signed_in).await;
    person.has_new_brand = has_new_brand;
    Ok((cookie, Json(person)))
}

#[utoipa::path(post, path = "/api/v1/account/session", tag = "Account", request_body = LogInRequest,
    responses((status = 200, body = PersonResponse), (status = 401, description = "No match"),
              (status = 400, description = "Wrong code"),
              (status = 428, description = "The password is right. Send it again with a code")))]
pub async fn create_session(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    ValidJson(body): ValidJson<LogInRequest>,
) -> ApiResult<Response> {
    let credentials = body.to_credentials();
    let code = body.code;
    state.accounts.take_try(&headers, &credentials.email)?;
    if code.is_some() {
        state.accounts.take_code_try(&credentials.email)?;
    }
    let service = &state.accounts.service;
    let opened = service.open_coded_session(&credentials, code.as_deref());
    let opened = opened.await?;
    state.accounts.delete_tries(&opened.person.email);
    save_new_device(&state, &headers, &opened.token).await;
    if let Some(answer) = build_left_answer(&opened) {
        return Ok(answer);
    }
    build_session_answer(&state, &opened, StatusCode::OK).await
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
    ValidJson(body): ValidJson<EmailRequest>,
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
    ValidJson(body): ValidJson<NewPasswordRequest>,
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
    ValidJson(body): ValidJson<LinkRequest>,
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
    ValidJson(body): ValidJson<EmailRequest>,
) -> ApiResult<Json<PersonResponse>> {
    let mut signed_in = load_signed_in(&headers, &state).await?;
    state.accounts.take_try(&headers, &signed_in.person.email)?;
    let service = &state.accounts.service;
    let saved = service.update_email(&signed_in.person, &body.email);
    signed_in.person = saved.await?;
    Ok(Json(build_person(&state, &signed_in).await))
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
