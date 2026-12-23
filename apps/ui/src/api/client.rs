use std::fmt;

use dioxus::prelude::document;
use reqwest::RequestBuilder;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

use crate::api::session::Connection;

#[derive(Clone, Debug, PartialEq)]
pub enum ApiError {
    MissingAdminKey,
    Network(String),
    Status(u16, String),
    Decode(String),
}

impl fmt::Display for ApiError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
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

fn find_key(connection: &Connection, kind: KeyKind) -> Option<String> {
    let key = match kind {
        KeyKind::Tenant => connection.api_key.trim(),
        KeyKind::Admin => connection.admin_key.trim(),
    };
    (!key.is_empty()).then(|| key.to_string())
}

async fn load_page_origin() -> String {
    document::eval("return window.location.origin;")
        .join::<String>()
        .await
        .unwrap_or_default()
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

struct Endpoint {
    url: String,
    key: Option<String>,
}

async fn build_endpoint(target: &ApiTarget<'_>) -> Result<Endpoint, ApiError> {
    match (target.kind, find_key(&target.connection, target.kind)) {
        (_, Some(key)) => Ok(Endpoint {
            url: build_url(&target.connection, target.path),
            key: Some(key),
        }),
        (KeyKind::Admin, None) => Err(ApiError::MissingAdminKey),
        (KeyKind::Tenant, None) => Ok(Endpoint {
            url: format!("{}/api/v1{}", load_page_origin().await, target.path),
            key: None,
        }),
    }
}

async fn send_request<T: DeserializeOwned>(
    request: RequestBuilder,
    key: Option<String>,
) -> Result<T, ApiError> {
    let request = match key {
        Some(key) => request.header("X-Api-Key", key),
        None => request,
    };
    let response = request
        .send()
        .await
        .map_err(|err| ApiError::Network(err.to_string()))?;
    read_answer(response).await
}

pub async fn fetch_json<T: DeserializeOwned>(target: ApiTarget<'_>) -> Result<T, ApiError> {
    let endpoint = build_endpoint(&target).await?;
    let request = reqwest::Client::new().get(&endpoint.url);
    send_request(request, endpoint.key).await
}

pub async fn send_json<B: Serialize, T: DeserializeOwned>(
    target: ApiTarget<'_>,
    body: &B,
) -> Result<T, ApiError> {
    let endpoint = build_endpoint(&target).await?;
    let request = reqwest::Client::new().post(&endpoint.url).json(body);
    send_request(request, endpoint.key).await
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ApiAction {
    Put,
    Delete,
}

pub async fn send_action<T: DeserializeOwned>(
    target: ApiTarget<'_>,
    action: ApiAction,
) -> Result<T, ApiError> {
    let endpoint = build_endpoint(&target).await?;
    let http = reqwest::Client::new();
    let request = match action {
        ApiAction::Put => http.put(&endpoint.url),
        ApiAction::Delete => http.delete(&endpoint.url),
    };
    send_request(request, endpoint.key).await
}

pub async fn fetch_text(target: ApiTarget<'_>) -> Result<String, ApiError> {
    let endpoint = build_endpoint(&target).await?;
    let request = reqwest::Client::new().get(&endpoint.url);
    let request = match endpoint.key {
        Some(key) => request.header("X-Api-Key", key),
        None => request,
    };
    let response = request
        .send()
        .await
        .map_err(|err| ApiError::Network(err.to_string()))?;
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|err| ApiError::Network(err.to_string()))?;
    if !status.is_success() {
        return Err(ApiError::Status(status.as_u16(), read_error_text(&body)));
    }
    Ok(body)
}
