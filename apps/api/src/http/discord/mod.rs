pub mod calls;
pub mod requests;

use std::sync::Arc;
use std::time::Duration;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use kilat_core::domain::discord::{
    DiscordLogin, DiscordRepository, DiscordRequest, DiscordStart, OldRequests, REQUEST_DAYS,
};
use kilat_core::domain::error::DomainError;
use kilat_core::infrastructure::secret_token::{build_secret_token, build_token_hash};
use kilat_core::infrastructure::signature_key::SignatureKey;
use serde::{Deserialize, Serialize};
use utoipa::OpenApi;
use uuid::Uuid;
use zod_rs::prelude::*;

use super::access::load_signed_in;
use super::error::ApiResult;
use super::valid_json::ValidJson;
use super::AppState;
use crate::add_body_rules;
use crate::add_request_schema;
use crate::http::body_rules::build_uuid_rule;

const CLOSED: &str = "Discord is not open on this server.";
const OLD_START: &str = "This login took too long. Start again.";
const TURN_PAUSE: Duration = Duration::from_mins(10);

pub struct DiscordSetup {
    pub requests: Arc<dyn DiscordRepository>,
    pub login: Arc<dyn DiscordLogin>,
    pub key: SignatureKey,
}

#[derive(Default, Serialize, utoipa::ToSchema)]
pub struct DiscordView {
    pub is_open: bool,
    pub is_connected: bool,
    pub kept_days: i64,
    pub requests: Vec<RequestView>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct RequestView {
    #[serde(flatten)]
    pub request: DiscordRequest,
    pub minutes_ago: i64,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct DiscordPage {
    pub page: String,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct DiscordPlace {
    pub project_id: Uuid,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct StartRequest {
    pub project_id: Uuid,
}

add_body_rules! {
    StartRequest => object().field("project_id", build_uuid_rule());
}

#[derive(Deserialize, utoipa::ToSchema, ZodSchema)]
pub struct CodeRequest {
    #[zod(max_length(200))]
    pub key: String,
    #[zod(max_length(500))]
    pub code: String,
}

add_request_schema!(CodeRequest);

#[derive(OpenApi)]
#[openapi(
    paths(
        get_discord,
        start_discord,
        connect_discord,
        delete_discord,
        calls::read_call,
        requests::set_answered,
        requests::remove_request,
        requests::restore_request
    ),
    tags((name = "Discord", description = "Messages that a person saved from Discord"))
)]
pub struct DiscordDoc;

pub fn build_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/discord", get(get_discord).delete(delete_discord))
        .route("/discord/start", post(start_discord))
        .route("/discord/finish", post(connect_discord))
        .route("/discord/calls", post(calls::read_call))
        .merge(requests::build_routes())
}

pub fn find_setup(state: &AppState) -> Result<&DiscordSetup, DomainError> {
    let closed = || DomainError::NotConfigured(CLOSED.to_string());
    state.accounts.discord.as_ref().ok_or_else(closed)
}

pub async fn load_person<'a>(
    state: &'a AppState,
    headers: &HeaderMap,
) -> Result<(&'a DiscordSetup, Uuid), DomainError> {
    let signed_in = load_signed_in(headers, state).await?;
    Ok((find_setup(state)?, signed_in.person.id))
}

async fn build_view((setup, person_id): (&DiscordSetup, Uuid)) -> Result<DiscordView, DomainError> {
    let now = Utc::now();
    let build = |request: DiscordRequest| RequestView {
        minutes_ago: (now - request.written_at).num_minutes(),
        request,
    };
    let requests = setup.requests.list_requests(person_id).await?;
    Ok(DiscordView {
        is_open: true,
        is_connected: setup.requests.has_user(person_id).await?,
        kept_days: REQUEST_DAYS,
        requests: requests.into_iter().map(build).collect(),
    })
}

#[utoipa::path(get, path = "/api/v1/discord", tag = "Discord",
    responses((status = 200, body = DiscordView, description = "The saved messages, the newest first")))]
pub async fn get_discord(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> ApiResult<Json<DiscordView>> {
    let person_id = load_signed_in(&headers, &state).await?.person.id;
    let Ok(setup) = find_setup(&state) else {
        return Ok(Json(DiscordView::default()));
    };
    Ok(Json(build_view((setup, person_id)).await?))
}

#[utoipa::path(post, path = "/api/v1/discord/start", tag = "Discord", request_body = StartRequest,
    responses((status = 200, body = DiscordPage, description = "The page of Discord where the person accepts kilat"),
              (status = 503, description = "Discord is not open on this server")))]
pub async fn start_discord(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    ValidJson(body): ValidJson<StartRequest>,
) -> ApiResult<Json<DiscordPage>> {
    let (setup, person_id) = load_person(&state, &headers).await?;
    let key = build_secret_token();
    let start = DiscordStart {
        key: build_token_hash(&key),
        person_id,
        project_id: body.project_id,
        started_at: Utc::now(),
    };
    setup.requests.save_start(&start).await?;
    let page = setup.login.build_page(&key);
    Ok(Json(DiscordPage { page }))
}

#[utoipa::path(post, path = "/api/v1/discord/finish", tag = "Discord", request_body = CodeRequest,
    responses((status = 200, body = DiscordPlace, description = "kilat knows the Discord account of this person"),
              (status = 400, description = "The login is old, or Discord refused the code")))]
pub async fn connect_discord(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    ValidJson(body): ValidJson<CodeRequest>,
) -> ApiResult<Json<DiscordPlace>> {
    let (setup, person_id) = load_person(&state, &headers).await?;
    let old = || DomainError::InvalidInput(OLD_START.to_string());
    let key = build_token_hash(&body.key);
    let start = setup.requests.take_start(&key).await?;
    let start = start.filter(|start| start.person_id == person_id);
    let start = start.filter(|start| !start.is_over(Utc::now()));
    let project_id = start.ok_or_else(old)?.project_id;
    let user_id = setup.login.find_user(&body.code).await?;
    let user_id = user_id.ok_or_else(old)?;
    setup.requests.save_user(person_id, &user_id).await?;
    Ok(Json(DiscordPlace { project_id }))
}

#[utoipa::path(delete, path = "/api/v1/discord", tag = "Discord",
    responses((status = 204, description = "kilat deleted the Discord account and all saved messages")))]
pub async fn delete_discord(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> ApiResult<StatusCode> {
    let (setup, person_id) = load_person(&state, &headers).await?;
    setup.requests.delete_user(person_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn run_old_requests(state: &AppState) {
    let Some(setup) = &state.accounts.discord else {
        return;
    };
    let mut clock = tokio::time::interval(TURN_PAUSE);
    loop {
        clock.tick().await;
        let old = OldRequests::build(Utc::now());
        if let Err(error) = setup.requests.delete_old_requests(old).await {
            tracing::warn!(%error, "The old Discord messages were not deleted.");
        }
    }
}
