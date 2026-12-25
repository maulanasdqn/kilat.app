use std::sync::Arc;

use axum::extract::{FromRequestParts, Request, State};
use axum::http::Method;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use chrono::Utc;
use kilat_core::domain::error::DomainError;

use super::access::WorkspaceMember;
use super::error::ApiError;
use super::AppState;

const WAITING_BRAND: &str = "This brand waits, because your plan has fewer brands. \
    You can still read and download its posts.";
const FREE_PARTS: [&str; 3] = ["/seen", "/used", "/posted"];

fn is_post_work(method: &Method, path: &str) -> bool {
    let is_write = *method == Method::POST || *method == Method::PUT;
    let is_free = FREE_PARTS.iter().any(|part| path.ends_with(part));
    is_write && path.contains("/posts") && !is_free
}

pub async fn stop_waiting_brand(
    State(state): State<Arc<AppState>>,
    request: Request,
    next: Next,
) -> Response {
    if !is_post_work(request.method(), request.uri().path()) {
        return next.run(request).await;
    }
    let (mut parts, body) = request.into_parts();
    let member = match WorkspaceMember::from_request_parts(&mut parts, &state).await {
        Ok(member) => member,
        Err(error) => return error.into_response(),
    };
    match state
        .accounts
        .waits
        .find_brand_wait(member.workspace_id)
        .await
    {
        Ok(Some(from)) if from <= Utc::now() => {
            ApiError(DomainError::QuotaExceeded(WAITING_BRAND.to_string())).into_response()
        }
        Ok(_) => next.run(Request::from_parts(parts, body)).await,
        Err(error) => ApiError(error).into_response(),
    }
}

#[cfg(test)]
#[path = "brand_gate_tests.rs"]
mod tests;
