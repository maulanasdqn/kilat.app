use std::fmt;

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

use crate::api::session::Connection;

#[derive(Clone, Debug, PartialEq)]
pub enum ApiError {
    MissingKey,
    MissingAdminKey,
    Network(String),
    Status(u16, String),
    Decode(String),
}

impl fmt::Display for ApiError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingKey => write!(formatter, "No API key is set. Add one in Settings."),
            Self::MissingAdminKey => {
                write!(
                    formatter,
                    "This page needs the admin key. Add it in Settings."
                )
            }
            Self::Network(reason) => write!(formatter, "The API did not answer: {reason}"),
            Self::Status(code, reason) => write!(formatter, "The API returned {code}: {reason}"),
            Self::Decode(reason) => write!(formatter, "The API answer was not valid: {reason}"),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum KeyKind {
    Tenant,
    Admin,
}

fn get_key(connection: &Connection, kind: KeyKind) -> Result<String, ApiError> {
    let key = match kind {
        KeyKind::Tenant => connection.api_key.trim(),
        KeyKind::Admin => connection.admin_key.trim(),
    };
    if key.is_empty() && kind == KeyKind::Admin {
        return Err(ApiError::MissingAdminKey);
    }
    if key.is_empty() {
        return Err(ApiError::MissingKey);
    }
    Ok(key.to_string())
}

fn build_url(connection: &Connection, path: &str) -> String {
    let base = connection.api_url.trim().trim_end_matches('/');
    format!("{base}/api/v1{path}")
}

fn read_error_text(body: &str) -> String {
    serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|value| value.get("error").and_then(Value::as_str).map(String::from))
        .unwrap_or_else(|| body.chars().take(200).collect())
}

async fn read_answer<T: DeserializeOwned>(response: reqwest::Response) -> Result<T, ApiError> {
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|err| ApiError::Network(err.to_string()))?;
    if !status.is_success() {
        return Err(ApiError::Status(status.as_u16(), read_error_text(&body)));
    }
    serde_json::from_str(&body).map_err(|err| ApiError::Decode(err.to_string()))
}

pub struct ApiTarget<'a> {
    pub connection: Connection,
    pub kind: KeyKind,
    pub path: &'a str,
}

impl<'a> ApiTarget<'a> {
    pub fn build_tenant_target(connection: Connection, path: &'a str) -> Self {
        Self {
            connection,
            kind: KeyKind::Tenant,
            path,
        }
    }

    pub fn build_admin_target(connection: Connection, path: &'a str) -> Self {
        Self {
            connection,
            kind: KeyKind::Admin,
            path,
        }
    }
}

pub async fn fetch_json<T: DeserializeOwned>(target: ApiTarget<'_>) -> Result<T, ApiError> {
    let key = get_key(&target.connection, target.kind)?;
    let response = reqwest::Client::new()
        .get(build_url(&target.connection, target.path))
        .header("X-Api-Key", key)
        .send()
        .await
        .map_err(|err| ApiError::Network(err.to_string()))?;
    read_answer(response).await
}

pub async fn send_json<B: Serialize, T: DeserializeOwned>(
    target: ApiTarget<'_>,
    body: &B,
) -> Result<T, ApiError> {
    let key = get_key(&target.connection, target.kind)?;
    let response = reqwest::Client::new()
        .post(build_url(&target.connection, target.path))
        .header("X-Api-Key", key)
        .json(body)
        .send()
        .await
        .map_err(|err| ApiError::Network(err.to_string()))?;
    read_answer(response).await
}
