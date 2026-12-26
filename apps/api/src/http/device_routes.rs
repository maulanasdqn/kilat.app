use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::header::USER_AGENT;
use axum::http::HeaderMap;
use axum::routing::{delete, get};
use axum::{Json, Router};
use kilat_core::domain::device::{format_device_name, Device};
use kilat_core::infrastructure::secret_token::build_token_hash;
use uuid::Uuid;

use super::error::ApiResult;
use super::phone_routes::load_session;
use super::AppState;

pub fn build_routes() -> Router<Arc<AppState>> {
    let all = get(list_devices).delete(delete_other_devices);
    Router::new()
        .route("/account/devices", all)
        .route("/account/devices/{id}", delete(delete_device))
}

pub fn find_device_name(headers: &HeaderMap) -> Option<String> {
    let browser = headers.get(USER_AGENT).and_then(|text| text.to_str().ok());
    browser.and_then(format_device_name)
}

pub async fn save_device(state: &AppState, headers: &HeaderMap, session: &str) {
    let Some(name) = find_device_name(headers) else {
        return;
    };
    if let Err(error) = state.accounts.devices.save_device(session, &name).await {
        tracing::warn!(%error, "Did not save the name of a device.");
    }
}

pub async fn save_new_device(state: &AppState, headers: &HeaderMap, token: &str) {
    save_device(state, headers, &build_token_hash(token)).await;
}

async fn build_list(state: &AppState, session: &str) -> ApiResult<Json<Vec<Device>>> {
    let rows = state.accounts.devices.list_devices(session).await?;
    Ok(Json(rows))
}

#[utoipa::path(get, path = "/api/v1/account/devices", tag = "Account",
    responses((status = 200, body = [Device], description = "Where the person is logged in"),
              (status = 401, description = "No session")))]
pub async fn list_devices(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> ApiResult<Json<Vec<Device>>> {
    let session = load_session(&headers, &state).await?;
    save_device(&state, &headers, &session).await;
    build_list(&state, &session).await
}

#[utoipa::path(delete, path = "/api/v1/account/devices/{id}", tag = "Account",
    responses((status = 200, body = [Device], description = "The device must log in again"),
              (status = 401, description = "No session")))]
pub async fn delete_device(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Vec<Device>>> {
    let session = load_session(&headers, &state).await?;
    state.accounts.devices.delete_device(&session, id).await?;
    build_list(&state, &session).await
}

#[utoipa::path(delete, path = "/api/v1/account/devices", tag = "Account",
    responses((status = 200, body = [Device], description = "Only this device stays logged in"),
              (status = 401, description = "No session")))]
pub async fn delete_other_devices(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> ApiResult<Json<Vec<Device>>> {
    let session = load_session(&headers, &state).await?;
    let devices = &state.accounts.devices;
    devices.delete_other_devices(&session).await?;
    build_list(&state, &session).await
}
