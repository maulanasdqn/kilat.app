use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

use kilat_core::domain::error::DomainError;

const PAYMENT_SILENT: &str = "The payment service did not answer. Tap again to finish.";

pub struct ApiError(pub DomainError);

impl From<DomainError> for ApiError {
    fn from(err: DomainError) -> Self {
        Self(err)
    }
}

fn build_limit_reply(message: &str) -> (StatusCode, String) {
    (StatusCode::TOO_MANY_REQUESTS, message.to_string())
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match &self.0 {
            DomainError::NotFound(msg) => (StatusCode::NOT_FOUND, msg.clone()),
            DomainError::AlreadyExists(msg) => (StatusCode::CONFLICT, msg.clone()),
            DomainError::Unauthorized => (StatusCode::UNAUTHORIZED, "unauthorized".to_string()),
            DomainError::WrongCredentials => (StatusCode::UNAUTHORIZED, self.0.to_string()),
            DomainError::TooManyTries => (StatusCode::TOO_MANY_REQUESTS, self.0.to_string()),
            DomainError::Forbidden(msg) => (StatusCode::FORBIDDEN, msg.clone()),
            DomainError::RateLimitExceeded => build_limit_reply("rate limit exceeded"),
            DomainError::ConcurrencyLimitExceeded => {
                build_limit_reply("concurrency limit exceeded")
            }
            DomainError::TenantInactive => (StatusCode::FORBIDDEN, "tenant inactive".to_string()),
            DomainError::InvalidInput(msg) => (StatusCode::BAD_REQUEST, msg.clone()),
            DomainError::QuotaExceeded(msg) => (StatusCode::PAYMENT_REQUIRED, msg.clone()),
            DomainError::NotConfigured(msg) => (StatusCode::SERVICE_UNAVAILABLE, msg.clone()),
            DomainError::ScrapeBlocked => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "scrape blocked by target site".to_string(),
            ),
            DomainError::Upstream(msg) => {
                tracing::warn!("upstream error: {msg}");
                (
                    StatusCode::BAD_GATEWAY,
                    "upstream service unavailable".to_string(),
                )
            }
            DomainError::WriterSilent(msg) => (StatusCode::BAD_GATEWAY, msg.clone()),
            DomainError::PaymentSilent(msg) => {
                tracing::warn!("payment service error: {msg}");
                (StatusCode::BAD_GATEWAY, PAYMENT_SILENT.to_string())
            }
            DomainError::Internal(err) => {
                tracing::error!("internal error: {err:#}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal server error".to_string(),
                )
            }
        };

        let body = json!({ "error": message });
        (status, Json(body)).into_response()
    }
}

pub type ApiResult<T> = std::result::Result<T, ApiError>;
