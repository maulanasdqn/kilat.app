use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::State;
use axum::http::HeaderMap;
use axum::routing::get;
use axum::{Json, Router};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::phone::{Phone, PhoneRepository, PhoneSender};
use kilat_core::infrastructure::secret_token::build_token_hash;
use serde::Serialize;

use super::access::load_signed_in;
use super::error::ApiResult;
use super::session_cookie::find_session_token;
use super::AppState;

pub struct PhoneState {
    pub phones: Arc<dyn PhoneRepository>,
    pub sender: Arc<dyn PhoneSender>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct PhoneView {
    pub is_open: bool,
    pub public_key: String,
    pub address: Option<String>,
}

pub fn build_routes() -> Router<Arc<AppState>> {
    let own = get(get_phone).put(save_phone).delete(delete_phone);
    Router::new().route("/account/phone", own)
}

pub async fn load_session(headers: &HeaderMap, state: &AppState) -> Result<String, DomainError> {
    load_signed_in(headers, state).await?;
    let token = find_session_token(headers).ok_or(DomainError::Unauthorized)?;
    Ok(build_token_hash(&token))
}

async fn build_view(state: &AppState, session: &str) -> ApiResult<Json<PhoneView>> {
    let PhoneState { phones, sender } = &state.accounts.phones;
    let found = phones.find_phone(session).await?;
    Ok(Json(PhoneView {
        is_open: state.marketing.posts.service.is_some(),
        public_key: sender.get_public_key().to_string(),
        address: found.map(|phone| phone.address),
    }))
}

#[utoipa::path(get, path = "/api/v1/account/phone", tag = "Account",
    responses((status = 200, body = PhoneView, description = "The phone of this login"),
              (status = 401, description = "No session")))]
pub async fn get_phone(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> ApiResult<Json<PhoneView>> {
    let session = load_session(&headers, &state).await?;
    build_view(&state, &session).await
}

#[utoipa::path(put, path = "/api/v1/account/phone", tag = "Account", request_body = Phone,
    responses((status = 200, body = PhoneView, description = "kilat sends the reminders here"),
              (status = 400, description = "kilat does not know the push service")))]
pub async fn save_phone(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    ValidJson(phone): ValidJson<Phone>,
) -> ApiResult<Json<PhoneView>> {
    let session = load_session(&headers, &state).await?;
    let PhoneState { phones, sender } = &state.accounts.phones;
    phone.validate(sender.as_ref())?;
    phones.save_phone(&session, &phone).await?;
    build_view(&state, &session).await
}

#[utoipa::path(delete, path = "/api/v1/account/phone", tag = "Account",
    responses((status = 200, body = PhoneView, description = "kilat sends no reminder here"),
              (status = 401, description = "No session")))]
pub async fn delete_phone(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> ApiResult<Json<PhoneView>> {
    let session = load_session(&headers, &state).await?;
    let phones = &state.accounts.phones.phones;
    phones.delete_session_phone(&session).await?;
    build_view(&state, &session).await
}
