use crate::http::valid_json::ValidJson;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use axum::{Json, Router};
use kilat_core::domain::account::Credentials;
use kilat_core::domain::error::DomainError;
use uuid::Uuid;

use super::access::load_signed_in;
use super::account_requests::LinkRequest;
use super::error::ApiResult;
use super::marketing::billing::get_service;
use super::person_answer::{build_person, PersonResponse};
use super::AppState;

const BILL_WAITS: [u64; 3] = [0, 5, 60];

pub fn build_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/account/new-email", post(send_email_change))
        .route("/account/new-email/saved", post(save_new_email))
}

#[utoipa::path(post, path = "/api/v1/account/new-email", tag = "Account", request_body = Credentials,
    responses((status = 202, description = "An email is on its way to the new address"),
              (status = 400, description = "Not an email, the same email, or a wrong password")))]
pub async fn send_email_change(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    ValidJson(body): ValidJson<Credentials>,
) -> ApiResult<StatusCode> {
    let person = load_signed_in(&headers, &state).await?.person;
    state.accounts.take_try(&headers, &person.email)?;
    let service = &state.accounts.service;
    service.send_email_change(&person, &body).await?;
    Ok(StatusCode::ACCEPTED)
}

#[utoipa::path(post, path = "/api/v1/account/new-email/saved", tag = "Account",
    request_body = LinkRequest,
    responses((status = 200, body = PersonResponse, description = "The person logs in with the new email"),
              (status = 400, description = "Old link"),
              (status = 409, description = "The email has an account")))]
pub async fn save_new_email(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    ValidJson(body): ValidJson<LinkRequest>,
) -> ApiResult<Json<PersonResponse>> {
    let person_id = load_signed_in(&headers, &state).await?.person.id;
    let support = state.accounts.support_email.as_deref();
    let service = &state.accounts.service;
    let saved = service.accept_new_email((person_id, &body.token), support);
    let saved = saved.await?;
    if let Some(account_id) = saved.account_id {
        let bills = state.clone();
        tokio::spawn(async move { save_bill_email(&bills, (account_id, &saved.email)).await });
    }
    let signed_in = load_signed_in(&headers, &state).await?;
    Ok(Json(build_person(&state, &signed_in).await))
}

async fn save_bill_email(state: &AppState, (account_id, email): (Uuid, &str)) {
    let Ok(service) = get_service(state) else {
        return;
    };
    let mut failure = None::<DomainError>;
    for wait in BILL_WAITS {
        tokio::time::sleep(Duration::from_secs(wait)).await;
        match service.save_bill_email(account_id, email).await {
            Ok(()) => return,
            Err(error) => failure = Some(error),
        }
    }
    if let Some(error) = failure {
        tracing::error!(%error, %account_id, "The bills of an account go to its old email.");
    }
}
