use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use axum::Router;
use uuid::Uuid;

use super::load_person;
use crate::http::error::ApiResult;
use crate::http::AppState;

pub fn build_routes() -> Router<Arc<AppState>> {
    let removed = post(remove_request).delete(restore_request);
    Router::new()
        .route("/discord/requests/{id}/answered", post(set_answered))
        .route("/discord/requests/{id}/removed", removed)
}

#[utoipa::path(post, path = "/api/v1/discord/requests/{id}/answered", tag = "Discord",
    responses((status = 204, description = "The person answered this message in Discord")))]
pub async fn set_answered(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
) -> ApiResult<StatusCode> {
    let (setup, person_id) = load_person(&state, &headers).await?;
    setup.requests.set_answered(person_id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path = "/api/v1/discord/requests/{id}/removed", tag = "Discord",
    responses((status = 204, description = "The message is not in the list. kilat deletes it soon")))]
pub async fn remove_request(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
) -> ApiResult<StatusCode> {
    let (setup, person_id) = load_person(&state, &headers).await?;
    setup.requests.set_removed(person_id, id, true).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(delete, path = "/api/v1/discord/requests/{id}/removed", tag = "Discord",
    responses((status = 204, description = "The message is in the list again")))]
pub async fn restore_request(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
) -> ApiResult<StatusCode> {
    let (setup, person_id) = load_person(&state, &headers).await?;
    setup.requests.set_removed(person_id, id, false).await?;
    Ok(StatusCode::NO_CONTENT)
}
