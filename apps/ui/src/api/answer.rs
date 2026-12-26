use std::fmt;

use reqwest::RequestBuilder;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::api::connection::Loss;

const BAD_REQUEST: u16 = 400;
const UNAUTHORIZED: u16 = 401;
const PAYMENT_REQUIRED: u16 = 402;
const CONFLICT: u16 = 409;
const MISSING_STATUS: u16 = 404;
const CODE_MISSING: u16 = 428;
const FIRST_SERVER_ERROR: u16 = 500;
const PLAIN_REASON: &str = "kilat could not do this. Try again in a minute.";

#[derive(Clone, Debug, PartialEq)]
pub enum ApiError {
    Network(String),
    Break,
    Status(u16, String),
    Decode(String),
}

impl ApiError {
    pub fn is_conflict(&self) -> bool {
        matches!(self, Self::Status(CONFLICT, _))
    }

    pub fn is_missing(&self) -> bool {
        matches!(self, Self::Status(MISSING_STATUS, _))
    }

    pub fn is_refused(&self) -> bool {
        matches!(self, Self::Status(BAD_REQUEST, _))
    }

    pub fn is_invalid(&self) -> bool {
        matches!(self, Self::Status(BAD_REQUEST, _))
    }

    pub fn is_quota(&self) -> bool {
        matches!(self, Self::Status(PAYMENT_REQUIRED, _))
    }

    pub fn is_code_missing(&self) -> bool {
        matches!(self, Self::Status(CODE_MISSING, _))
    }

    pub fn is_signed_out(&self) -> bool {
        matches!(self, Self::Status(UNAUTHORIZED, _))
    }

    pub fn is_server_fault(&self) -> bool {
        matches!(
            self,
            Self::Status(FIRST_SERVER_ERROR.., _) | Self::Decode(_)
        )
    }

    pub fn find_loss(&self) -> Option<Loss> {
        match self {
            Self::Network(_) => Some(Loss::Connection),
            Self::Break => Some(Loss::Server),
            _ => None,
        }
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Network(_) => write!(
                formatter,
                "kilat did not answer. Look at your connection and try again."
            ),
            Self::Break => write!(formatter, "kilat has a short break. Try again in a minute."),
            Self::Status(_, reason) => write!(formatter, "{reason}"),
            Self::Decode(_) => write!(
                formatter,
                "kilat could not read the answer. Try again in a minute."
            ),
        }
    }
}

fn build_status_error(status: u16, body: &str) -> ApiError {
    let value = serde_json::from_str::<Value>(body).unwrap_or_default();
    match value.get("error").and_then(Value::as_str) {
        Some(reason) => ApiError::Status(status, reason.to_string()),
        None if status >= FIRST_SERVER_ERROR => ApiError::Break,
        None => ApiError::Status(status, PLAIN_REASON.to_string()),
    }
}

pub async fn load_answer(request: RequestBuilder) -> Result<String, ApiError> {
    let build_error = |err: reqwest::Error| ApiError::Network(err.to_string());
    let response = request.send().await.map_err(build_error)?;
    let status = response.status();
    let body = response.text().await.map_err(build_error)?;
    if status.is_success() {
        return Ok(body);
    }
    Err(build_status_error(status.as_u16(), &body))
}

pub fn read_json<T: DeserializeOwned>(body: &str) -> Result<T, ApiError> {
    serde_json::from_str(body).map_err(|err| ApiError::Decode(err.to_string()))
}

#[cfg(test)]
#[path = "answer_tests.rs"]
mod tests;
