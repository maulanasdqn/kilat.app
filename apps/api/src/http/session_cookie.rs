use axum::http::header::{HeaderName, COOKIE, SET_COOKIE};
use axum::http::HeaderMap;
use kilat_core::application::account_service::{AccountService, SESSION_DAYS};

const COOKIE_NAME: &str = "kilat_session";
const COOKIE_RULES: &str = "Path=/; HttpOnly; Secure; SameSite=Strict";
const DAY_SECONDS: i64 = 86_400;

pub fn build_session_cookie(token: &str) -> String {
    let max_age = SESSION_DAYS * DAY_SECONDS;
    format!("{COOKIE_NAME}={token}; {COOKIE_RULES}; Max-Age={max_age}")
}

pub async fn build_new_cookie(
    headers: &HeaderMap,
    service: &AccountService,
) -> Option<[(HeaderName, String); 1]> {
    let token = find_session_token(headers)?;
    match service.update_session(&token).await {
        Ok(is_new) => is_new.then(|| [(SET_COOKIE, build_session_cookie(&token))]),
        Err(err) => {
            tracing::warn!(error = %err, "Did not start the 30 days of a session again.");
            None
        }
    }
}

pub fn build_empty_cookie() -> String {
    format!("{COOKIE_NAME}=; {COOKIE_RULES}; Max-Age=0")
}

pub fn find_session_token(headers: &HeaderMap) -> Option<String> {
    headers
        .get_all(COOKIE)
        .iter()
        .filter_map(|line| line.to_str().ok())
        .flat_map(|line| line.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, token)| *name == COOKIE_NAME && !token.is_empty())
        .map(|(_, token)| token.to_string())
}

#[cfg(test)]
#[path = "session_cookie_tests.rs"]
mod tests;
