use std::fmt;

use dioxus::prelude::document;
use reqwest::RequestBuilder;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

const UNAUTHORIZED: u16 = 401;
const NOT_FOUND: u16 = 404;

#[derive(Clone, Debug, PartialEq)]
pub enum ApiError {
    Network(String),
    Status(u16, String),
    Decode(String),
}

impl ApiError {
    pub fn is_missing(&self) -> bool {
        matches!(self, Self::Status(NOT_FOUND, _))
    }

    pub fn is_signed_out(&self) -> bool {
        matches!(self, Self::Status(UNAUTHORIZED, _))
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Network(_) => write!(
                formatter,
                "kilat did not answer. Look at your connection and try again."
            ),
            Self::Status(_, reason) => write!(formatter, "{reason}"),
            Self::Decode(_) => write!(
                formatter,
                "kilat could not read the answer. Try again in a minute."
            ),
        }
    }
}

pub async fn load_page_origin() -> String {
    document::eval("return window.location.origin;")
        .join::<String>()
        .await
        .unwrap_or_default()
}

async fn build_url(path: &str) -> String {
    format!("{}/api/v1{path}", load_page_origin().await)
}

fn read_error_text(body: &str) -> String {
    serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|value| value.get("error").and_then(Value::as_str).map(String::from))
        .unwrap_or_else(|| body.chars().take(200).collect())
}

async fn load_answer(request: RequestBuilder) -> Result<String, ApiError> {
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

fn read_json<T: DeserializeOwned>(body: &str) -> Result<T, ApiError> {
    serde_json::from_str(body).map_err(|err| ApiError::Decode(err.to_string()))
}

pub async fn fetch_text(path: &str) -> Result<String, ApiError> {
    load_answer(reqwest::Client::new().get(build_url(path).await)).await
}

pub async fn fetch_json<T: DeserializeOwned>(path: &str) -> Result<T, ApiError> {
    read_json(&fetch_text(path).await?)
}

pub async fn send_json<B: Serialize, T: DeserializeOwned>(
    path: &str,
    body: &B,
) -> Result<T, ApiError> {
    let request = reqwest::Client::new().post(build_url(path).await);
    read_json(&load_answer(request.json(body)).await?)
}

pub async fn update_json<B: Serialize, T: DeserializeOwned>(
    path: &str,
    body: &B,
) -> Result<T, ApiError> {
    let request = reqwest::Client::new().put(build_url(path).await);
    read_json(&load_answer(request.json(body)).await?)
}

pub async fn send_quiet<B: Serialize>(path: &str, body: &B) -> Result<(), ApiError> {
    let request = reqwest::Client::new().post(build_url(path).await);
    load_answer(request.json(body)).await.map(|_| ())
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ApiAction {
    Post,
    Put,
    Delete,
}

pub async fn send_action<T: DeserializeOwned>(
    path: &str,
    action: ApiAction,
) -> Result<T, ApiError> {
    let http = reqwest::Client::new();
    let url = build_url(path).await;
    let request = match action {
        ApiAction::Post => http.post(url),
        ApiAction::Put => http.put(url),
        ApiAction::Delete => http.delete(url),
    };
    read_json(&load_answer(request).await?)
}

pub async fn delete_quiet(path: &str) -> Result<(), ApiError> {
    let url = build_url(path).await;
    load_answer(reqwest::Client::new().delete(url))
        .await
        .map(|_| ())
}
