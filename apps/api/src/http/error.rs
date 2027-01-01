use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

use kilat_core::domain::error::DomainError;

const PAYMENT_SILENT: &str = "The payment service did not answer. Tap again to finish.";
const TRY_LATER: &str = "This did not work. Try again in a minute.";

pub struct ApiError(pub DomainError);

impl From<DomainError> for ApiError {
    fn from(err: DomainError) -> Self {
        Self(err)
    }
}

fn build_limit_reply(message: &str) -> (StatusCode, String) {
    (StatusCode::TOO_MANY_REQUESTS, message.to_string())
}

fn build_silent_reply(reason: &str, message: &str) -> (StatusCode, String) {
    tracing::warn!("A service did not answer: {reason}");
    (StatusCode::BAD_GATEWAY, message.to_string())
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match &self.0 {
            DomainError::NotFound(msg) => (StatusCode::NOT_FOUND, msg.clone()),
            DomainError::AlreadyExists(msg) => (StatusCode::CONFLICT, msg.clone()),
            DomainError::Unauthorized => (StatusCode::UNAUTHORIZED, "unauthorized".to_string()),
            DomainError::WrongCredentials => (StatusCode::UNAUTHORIZED, self.0.to_string()),
            DomainError::CodeMissing => (StatusCode::PRECONDITION_REQUIRED, self.0.to_string()),
            DomainError::TooManyTries => (StatusCode::TOO_MANY_REQUESTS, self.0.to_string()),
            DomainError::Forbidden(msg) => (StatusCode::FORBIDDEN, msg.clone()),
            DomainError::RateLimitExceeded => {
                build_limit_reply("Too many requests came at the same time. Try again in a minute.")
            }
            DomainError::ConcurrencyLimitExceeded => {
                build_limit_reply("Too many searches run at the same time. Try again in a minute.")
            }
            DomainError::TenantInactive => (
                StatusCode::FORBIDDEN,
                "This workspace is closed. Ask its owner to open it again.".to_string(),
            ),
            DomainError::InvalidInput(msg) => (StatusCode::BAD_REQUEST, msg.clone()),
            DomainError::QuotaExceeded(msg) => (StatusCode::PAYMENT_REQUIRED, msg.clone()),
            DomainError::NotConfigured(msg) => (StatusCode::SERVICE_UNAVAILABLE, msg.clone()),
            DomainError::ScrapeBlocked => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "This website does not let kilat read it. Try a different address.".to_string(),
            ),
            DomainError::Upstream(msg) => build_silent_reply(msg, TRY_LATER),
            DomainError::WriterSilent(msg) => (StatusCode::BAD_GATEWAY, msg.clone()),
            DomainError::PaymentSilent(msg) => build_silent_reply(msg, PAYMENT_SILENT),
            DomainError::Internal(err) => {
                tracing::error!("internal error: {err:#}");
                (StatusCode::INTERNAL_SERVER_ERROR, TRY_LATER.to_string())
            }
        };

        let body = json!({ "error": message });
        (status, Json(body)).into_response()
    }
}

pub type ApiResult<T> = std::result::Result<T, ApiError>;
