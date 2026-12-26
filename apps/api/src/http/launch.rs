use std::sync::Arc;

use axum::extract::State;
use axum::http::header::ACCEPT_LANGUAGE;
use axum::http::HeaderMap;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::{DateTime, Duration, Utc};
use kilat_core::application::launch_mail::build_launch_mail;
use kilat_core::domain::account::build_email_key;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::launch::{
    read_browser_language, read_launch_source, LaunchSource, LaunchTurn, LaunchVisitor,
};
use kilat_core::domain::validation::validate_email;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use zod_rs::prelude::*;

use super::accounts::find_address;
use super::auth::AdminAuth;
use super::error::ApiResult;
use super::valid_json::ValidJson;
use super::AppState;
use crate::add_body_rules;
use crate::http::body_rules::{build_name_rule, build_uuid_rule};

const SIGN_UP: &str = "/sign-up";
const OPEN_NOW: &str = "kilat is open. You can make your account now.";
const CLOSED: &str = "kilat does not save addresses at the moment.";
const TRIES_PER_ADDRESS: u32 = 10;
const RETRY_HOURS: i64 = 1;
const MAX_TRIES: u32 = 3;
const TURN_SIZE: usize = 50;
const TURN_SECONDS: u64 = 600;

#[derive(Deserialize, utoipa::ToSchema)]
pub struct LaunchRequest {
    pub email: String,
    pub source: Option<String>,
    pub key: Option<Uuid>,
}

add_body_rules! {
    LaunchRequest => object().field("email", build_name_rule()).optional_field("source", build_name_rule()).optional_field("key", build_uuid_rule());
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct LaunchAnswer {
    pub key: Uuid,
}

pub fn build_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/launch/visitors", post(save_launch_visitor))
        .route("/admin/launch/sources", get(list_launch_sources))
}

fn validate_list(state: &AppState, headers: &HeaderMap) -> Result<(), DomainError> {
    let accounts = &state.accounts;
    if accounts.is_sign_up_open {
        return Err(DomainError::Forbidden(OPEN_NOW.to_string()));
    }
    if !accounts.is_launch_open {
        return Err(DomainError::Forbidden(CLOSED.to_string()));
    }
    let key = format!("launch:{}", find_address(headers));
    let has_try = accounts.tries.try_take(&key, TRIES_PER_ADDRESS);
    has_try.then_some(()).ok_or(DomainError::TooManyTries)
}

#[utoipa::path(post, path = "/api/v1/launch/visitors", tag = "Account", request_body = LaunchRequest,
    responses((status = 200, body = LaunchAnswer), (status = 400, description = "The email is not valid"),
              (status = 403, description = "The list is closed")))]
pub async fn save_launch_visitor(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    ValidJson(body): ValidJson<LaunchRequest>,
) -> ApiResult<Json<LaunchAnswer>> {
    let email = build_email_key(&body.email);
    validate_email(&email)?;
    validate_list(&state, &headers)?;
    let language = headers.get(ACCEPT_LANGUAGE);
    let language = language.and_then(|header| header.to_str().ok());
    let key = body.key.unwrap_or_else(Uuid::new_v4);
    let visitor = LaunchVisitor {
        email,
        key,
        source: body.source.as_deref().and_then(read_launch_source),
        language: language.and_then(read_browser_language),
        created_at: Utc::now(),
    };
    state
        .accounts
        .launches
        .save_launch_visitor(&visitor)
        .await?;
    Ok(Json(LaunchAnswer { key }))
}

#[utoipa::path(get, path = "/api/v1/admin/launch/sources", tag = "Admin",
    security(("api_key" = [])), responses((status = 200, body = Vec<LaunchSource>)))]
pub async fn list_launch_sources(
    _admin: AdminAuth,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<Vec<LaunchSource>>> {
    Ok(Json(state.accounts.launches.list_launch_sources().await?))
}

pub async fn send_launch_mails(state: &AppState, now: DateTime<Utc>) -> Result<(), DomainError> {
    let accounts = &state.accounts;
    if !accounts.has_mail || !accounts.is_sign_up_open {
        return Ok(());
    }
    let turn = LaunchTurn {
        now,
        retry_before: now - Duration::hours(RETRY_HOURS),
        max_tries: MAX_TRIES,
        size: TURN_SIZE,
    };
    let credits = state.marketing.credits.as_ref();
    let trial_days = credits.map(|credits| credits.rules.trial_days);
    for email in accounts.launches.take_launch_emails(turn).await? {
        let link = accounts.service.build_page_link(SIGN_UP);
        let mail = build_launch_mail(&email, link, trial_days);
        match accounts.service.send_mail(&mail).await {
            Ok(()) => accounts.launches.delete_launch_visitor(&email).await?,
            Err(error) => tracing::error!(%error, "An email about the opening was not sent."),
        }
    }
    Ok(())
}

pub async fn run_launch_mails(state: &AppState) {
    let mut timer = tokio::time::interval(std::time::Duration::from_secs(TURN_SECONDS));
    timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        timer.tick().await;
        if let Err(error) = send_launch_mails(state, Utc::now()).await {
            tracing::error!(%error, "The emails about the opening did not start.");
        }
    }
}
