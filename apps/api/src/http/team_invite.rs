use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use axum::routing::post;
use axum::{Json, Router};
use kilat_core::infrastructure::secret_token::build_token_hash;
use serde::Serialize;
use uuid::Uuid;

use super::access::load_signed_in;
use super::account_requests::{LinkRequest, NewPasswordRequest};
use super::account_routes::build_session_answer;
use super::device_routes::save_new_device;
use super::error::ApiResult;
use super::person_answer::{build_person, PersonResponse};
use super::session_cookie::find_session_token;
use super::team::{find_brand_name, A_BRAND};
use super::AppState;

#[derive(Serialize, utoipa::ToSchema)]
pub struct InviteView {
    pub email: String,
    pub sender_email: String,
    pub brand_name: Option<String>,
    pub has_account: bool,
}

async fn send_join_news(state: &AppState, (id, email): (Uuid, &str)) {
    let service = &state.accounts.service;
    let sent = async {
        let name = find_brand_name(state, id).await?;
        let name = name.as_deref().unwrap_or(A_BRAND);
        service.send_join_news((id, name), email).await
    };
    if let Err(error) = sent.await {
        tracing::warn!(%error, "The owner did not get the email about a new person.");
    }
}

pub fn build_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/account/invite", post(read_invite))
        .route("/account/invite/accepted", post(accept_invite))
        .route("/account/invite/account", post(create_member))
}

#[utoipa::path(post, path = "/api/v1/account/invite", tag = "Account", request_body = LinkRequest,
    responses((status = 200, body = InviteView), (status = 400, description = "Old invite")))]
pub async fn read_invite(
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<LinkRequest>,
) -> ApiResult<Json<InviteView>> {
    let service = &state.accounts.service;
    let invite = service.find_invite(&body.token).await?;
    Ok(Json(InviteView {
        brand_name: find_brand_name(&state, invite.workspace_id).await?,
        has_account: service.has_account(&invite.email).await?,
        email: invite.email,
        sender_email: invite.sender_email,
    }))
}

#[utoipa::path(post, path = "/api/v1/account/invite/accepted", tag = "Account", request_body = LinkRequest,
    responses((status = 200, body = PersonResponse, description = "The person is in the team, and the brand is open"),
              (status = 400, description = "Old invite, or an invite for a different email")))]
pub async fn accept_invite(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    ValidJson(body): ValidJson<LinkRequest>,
) -> ApiResult<Json<PersonResponse>> {
    let signed_in = load_signed_in(&headers, &state).await?;
    let service = &state.accounts.service;
    let door = service.join_team(&signed_in.person, &body.token).await?;
    let id = door.workspace_id;
    if door.is_new {
        send_join_news(&state, (id, &signed_in.person.email)).await;
    }
    if let Some(token) = find_session_token(&headers) {
        let brands = &state.accounts.brands;
        brands.open_own_brand(&build_token_hash(&token), id).await?;
    }
    let signed_in = load_signed_in(&headers, &state).await?;
    Ok(Json(build_person(&state, &signed_in).await))
}

#[utoipa::path(post, path = "/api/v1/account/invite/account", tag = "Account", request_body = NewPasswordRequest,
    responses((status = 201, body = PersonResponse, description = "A new account with no own brand, in the team"),
              (status = 400, description = "Old invite or short password"), (status = 409)))]
pub async fn create_member(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    ValidJson(body): ValidJson<NewPasswordRequest>,
) -> ApiResult<Response> {
    state.accounts.validate_open()?;
    let service = &state.accounts.service;
    let invite = service.find_invite(&body.token).await?;
    let opened = service.create_member(&body.token, &body.password).await?;
    send_join_news(&state, (invite.workspace_id, &invite.email)).await;
    save_new_device(&state, &headers, &opened.token).await;
    build_session_answer(&state, &opened, StatusCode::CREATED).await
}
