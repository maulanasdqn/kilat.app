use std::sync::Arc;

use axum::extract::State;
use axum::http::header::SET_COOKIE;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use kilat_core::application::account_service::OpenSession;
use kilat_core::domain::account::{Credentials, EmailLinkKind, SignedIn};
use kilat_core::domain::error::DomainError;
use serde::Serialize;

use super::access::{load_signed_in, WorkspaceMember};
use super::account_requests::{EmailRequest, LinkRequest, NewPasswordRequest};
use super::brand_room::{load_open_brand, OpenBrand};
use super::error::ApiResult;
use super::free_brand::open_free_brand;
use super::marketing::credits::{self, OpenFeatures};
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
    pub has_new_brand: bool,
    #[serde(flatten)]
    pub features: OpenFeatures,
    #[serde(flatten)]
    pub brand: OpenBrand,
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

pub async fn build_person(state: &AppState, signed_in: &SignedIn) -> PersonResponse {
    let person = &signed_in.person;
    let brand = load_open_brand(state, signed_in).await;
    PersonResponse {
        email: person.email.clone(),
        has_new_brand: false,
        is_confirmed: person.is_confirmed(),
        is_team: state.accounts.is_team(person),
        features: credits::load_features(state, signed_in).await,
        brand: brand.unwrap_or_else(|error| {
            tracing::warn!(%error, "The open brand was not read.");
            OpenBrand::default()
        }),
    }
}

async fn build_session_answer(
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
    Json(body): Json<Credentials>,
) -> ApiResult<Response> {
    state.accounts.validate_open()?;
    state.accounts.take_try(&headers, &body.email)?;
    let opened = state.accounts.service.create_account(&body).await?;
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
    let (signed_in, has_new_brand) = open_free_brand(&state, token.as_deref(), signed_in).await?;
    let mut person = build_person(&state, &signed_in).await;
    person.has_new_brand = has_new_brand;
    Ok((cookie, Json(person)))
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
