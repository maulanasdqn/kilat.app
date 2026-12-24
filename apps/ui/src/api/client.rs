use dioxus::prelude::document;
use reqwest::Client;
use reqwest::RequestBuilder;
use serde::de::DeserializeOwned;
use serde::Serialize;

use crate::api::answer::load_answer;
use crate::api::answer::read_json;
pub use crate::api::answer::ApiError;
use crate::api::connection::delete_loss;
use crate::api::connection::find_old_answer;
use crate::api::connection::is_signed_in;
use crate::api::connection::save_answer;
use crate::api::connection::save_loss;
use crate::api::connection::wait_for_connection;
use crate::api::connection::wait_for_login;
use crate::api::early::delete_early_answers;
use crate::api::early::find_early_answer;

const SESSION_PATH: &str = "/account/session";

pub async fn load_page_origin() -> String {
    document::eval("return window.location.origin;")
        .join::<String>()
        .await
        .unwrap_or_default()
}

fn build_url(origin: &str, path: &str) -> String {
    format!("{origin}/api/v1{path}")
}

fn has_old_login(path: &str, error: &ApiError) -> bool {
    error.is_signed_out() && is_signed_in() && path != SESSION_PATH
}

fn save_connection(answer: &Result<String, ApiError>) {
    match answer.as_ref().err().and_then(ApiError::find_loss) {
        Some(loss) => save_loss(loss),
        None => delete_loss(),
    }
}

async fn send_request(
    path: &str,
    build: impl Fn(&str) -> RequestBuilder,
) -> Result<String, ApiError> {
    let origin = load_page_origin().await;
    let url = build_url(&origin, path);
    loop {
        let answer = load_answer(build(&url)).await;
        if origin.is_empty() {
            return answer;
        }
        save_connection(&answer);
        match answer {
            Err(error) if has_old_login(path, &error) => wait_for_login().await,
            answer => return answer,
        }
    }
}

async fn send_change(
    path: &str,
    build: impl Fn(&str) -> RequestBuilder,
) -> Result<String, ApiError> {
    delete_early_answers();
    send_request(path, build).await
}

pub async fn is_answer_back() -> bool {
    let url = build_url(&load_page_origin().await, "/account");
    let answer = load_answer(Client::new().get(url)).await;
    save_connection(&answer);
    answer.map_or_else(|error| error.find_loss().is_none(), |_| true)
}

pub async fn fetch_text(path: &str) -> Result<String, ApiError> {
    if let Some(body) = find_early_answer(path) {
        save_answer(path, &body);
        return Ok(body);
    }
    loop {
        let answer = send_request(path, |url| Client::new().get(url)).await;
        match answer {
            Ok(body) => {
                save_answer(path, &body);
                return Ok(body);
            }
            Err(error) if error.find_loss().is_none() => return Err(error),
            Err(error) => {
                if load_page_origin().await.is_empty() {
                    return Err(error);
                }
                if let Some(old) = find_old_answer(path) {
                    return Ok(old);
                }
                wait_for_connection().await;
            }
        }
    }
}

pub async fn fetch_json<T: DeserializeOwned>(path: &str) -> Result<T, ApiError> {
    read_json(&fetch_text(path).await?)
}

pub async fn send_json<B: Serialize, T: DeserializeOwned>(
    path: &str,
    body: &B,
) -> Result<T, ApiError> {
    let answer = send_change(path, |url| Client::new().post(url).json(body));
    read_json(&answer.await?)
}

pub async fn update_json<B: Serialize, T: DeserializeOwned>(
    path: &str,
    body: &B,
) -> Result<T, ApiError> {
    let answer = send_change(path, |url| Client::new().put(url).json(body));
    read_json(&answer.await?)
}

pub async fn update_quiet<B: Serialize>(path: &str, body: &B) -> Result<(), ApiError> {
    let answer = send_change(path, |url| Client::new().put(url).json(body));
    answer.await.map(|_| ())
}

pub async fn send_quiet<B: Serialize>(path: &str, body: &B) -> Result<(), ApiError> {
    let answer = send_change(path, |url| Client::new().post(url).json(body));
    answer.await.map(|_| ())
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
    let answer = send_change(path, |url| match action {
        ApiAction::Post => Client::new().post(url),
        ApiAction::Put => Client::new().put(url),
        ApiAction::Delete => Client::new().delete(url),
    });
    read_json(&answer.await?)
}

pub async fn delete_quiet(path: &str) -> Result<(), ApiError> {
    let answer = send_change(path, |url| Client::new().delete(url));
    answer.await.map(|_| ())
}
