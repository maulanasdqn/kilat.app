use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use kilat_core::domain::account::Person;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::second_step::OwnerProof;
use kilat_core::infrastructure::code_picture::{build_code_picture, CodePicture};
use zod_rs::prelude::*;

use crate::add_request_schema;
use serde::{Deserialize, Serialize};

use super::access::load_signed_in;
use super::error::ApiResult;
use super::AppState;

#[derive(Serialize, utoipa::ToSchema)]
pub struct StepView {
    pub is_open: bool,
    pub started_at: Option<DateTime<Utc>>,
    pub spare_codes: usize,
    pub has_key: bool,
    pub is_lost: bool,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct StepKeyView {
    pub key: String,
    pub address: String,
    pub picture: CodePicture,
    pub has_old_key: bool,
}

#[derive(Deserialize, ZodSchema, utoipa::ToSchema)]
pub struct CodeRequest {
    #[zod(min_length(1), max_length(20))]
    pub code: String,
}

add_request_schema!(CodeRequest);

#[derive(Serialize, utoipa::ToSchema)]
pub struct SpareCodesView {
    pub codes: Vec<String>,
}

pub fn build_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/account/step", get(get_step).put(start_step))
        .route("/account/step/lost", delete(hide_lost_step))
        .route("/account/step/key", post(create_step_key))
        .route("/account/step/codes", post(create_spare_codes))
        .route("/account/step/off", post(stop_step))
}

async fn load_person(headers: &HeaderMap, state: &AppState) -> Result<Person, DomainError> {
    let person = load_signed_in(headers, state).await?.person;
    state.accounts.take_code_try(&person.email)?;
    Ok(person)
}

#[utoipa::path(get, path = "/api/v1/account/step", tag = "Account",
    responses((status = 200, body = StepView, description = "Does kilat ask for a code at log in?"),
              (status = 401, description = "No session")))]
pub async fn get_step(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> ApiResult<Json<StepView>> {
    let person_id = load_signed_in(&headers, &state).await?.person.id;
    let step = state.accounts.service.load_step(person_id).await?;
    Ok(Json(StepView {
        is_open: step.is_open,
        started_at: step.started_at,
        spare_codes: step.spare_codes,
        has_key: step.has_key,
        is_lost: step.is_lost,
    }))
}

#[utoipa::path(delete, path = "/api/v1/account/step/lost", tag = "Account",
    responses((status = 204, description = "kilat does not say again that the second step of Zonehook did not move"),
              (status = 401, description = "No session")))]
pub async fn hide_lost_step(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> ApiResult<StatusCode> {
    let person_id = load_signed_in(&headers, &state).await?.person.id;
    state.accounts.service.hide_lost_step(person_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path = "/api/v1/account/step/key", tag = "Account",
    request_body = OwnerProof,
    responses((status = 200, body = StepKeyView, description = "The key for the code app. It works after the person sends its first code"),
              (status = 400, description = "Wrong password or code"), (status = 428, description = "It is on, so send a code"),
              (status = 503, description = "BLOG_KEY is not set")))]
pub async fn create_step_key(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    ValidJson(body): ValidJson<OwnerProof>,
) -> ApiResult<Json<StepKeyView>> {
    let person = load_person(&headers, &state).await?;
    let service = &state.accounts.service;
    let built = service.build_step_key(&person, &body).await?;
    state.accounts.delete_tries(&person.email);
    Ok(Json(StepKeyView {
        picture: build_code_picture(&built.address)?,
        key: built.key,
        address: built.address,
        has_old_key: built.has_old_key,
    }))
}

#[utoipa::path(put, path = "/api/v1/account/step", tag = "Account", request_body = CodeRequest,
    responses((status = 200, body = SpareCodesView, description = "kilat asks for a code now. The backup codes come only the first time"),
              (status = 400, description = "Wrong code, or an old key")))]
pub async fn start_step(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    ValidJson(body): ValidJson<CodeRequest>,
) -> ApiResult<Json<SpareCodesView>> {
    let person = load_person(&headers, &state).await?;
    let service = &state.accounts.service;
    let codes = service.start_step(&person, &body.code).await?;
    state.accounts.delete_tries(&person.email);
    Ok(Json(SpareCodesView { codes }))
}

#[utoipa::path(post, path = "/api/v1/account/step/codes", tag = "Account",
    request_body = OwnerProof,
    responses((status = 200, body = SpareCodesView, description = "New backup codes. The old codes do not work now"),
              (status = 400, description = "Wrong code, or it is off")))]
pub async fn create_spare_codes(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    ValidJson(body): ValidJson<OwnerProof>,
) -> ApiResult<Json<SpareCodesView>> {
    let person = load_person(&headers, &state).await?;
    let service = &state.accounts.service;
    let codes = service.build_codes(&person, &body).await?;
    state.accounts.delete_tries(&person.email);
    Ok(Json(SpareCodesView { codes }))
}

#[utoipa::path(post, path = "/api/v1/account/step/off", tag = "Account",
    request_body = OwnerProof,
    responses((status = 204, description = "kilat asks only for the password"),
              (status = 400, description = "Wrong code")))]
pub async fn stop_step(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    ValidJson(body): ValidJson<OwnerProof>,
) -> ApiResult<StatusCode> {
    let person = load_person(&headers, &state).await?;
    let service = &state.accounts.service;
    service.stop_step(&person, &body).await?;
    state.accounts.delete_tries(&person.email);
    Ok(StatusCode::NO_CONTENT)
}
