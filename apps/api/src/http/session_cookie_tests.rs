use std::sync::Arc;

use chrono::{Duration, Utc};
use kilat_core::adapter::memory::{MemoryAccountRepository, MemoryMailer};
use kilat_core::application::account_service::AccountPorts;
use kilat_core::domain::account::SessionDraft;
use kilat_core::domain::account_port::AccountRepository;
use kilat_core::infrastructure::secret_token::build_token_hash;
use uuid::Uuid;

use super::*;

fn build_headers(cookie: &str) -> HeaderMap {
    let mut headers = HeaderMap::new();
    let line = cookie.parse().expect("The cookie line is not valid.");
    headers.insert(COOKIE, line);
    headers
}

#[test]
fn find_session_among_cookies() {
    let headers = build_headers("theme=dark; kilat_session=abc; other=1");
    assert_eq!(find_session_token(&headers).as_deref(), Some("abc"));
}

#[test]
fn find_missing_session_cookie() {
    assert_eq!(
        find_session_token(&build_headers("xkilat_session=abc")),
        None
    );
    assert_eq!(find_session_token(&build_headers("kilat_session=")), None);
    assert_eq!(find_session_token(&HeaderMap::new()), None);
}

#[test]
fn build_cookie_without_script() {
    let cookie = build_session_cookie("abc");
    assert!(cookie.starts_with("kilat_session=abc; "));
    for rule in ["HttpOnly", "Secure", "SameSite=Strict", "Max-Age=2592000"] {
        assert!(cookie.contains(rule));
    }
    assert!(build_empty_cookie().contains("Max-Age=0"));
}

#[tokio::test]
async fn send_new_cookie() {
    let accounts = Arc::new(MemoryAccountRepository::default());
    let service = AccountService::build(AccountPorts {
        accounts: accounts.clone(),
        mailer: Arc::new(MemoryMailer::default()),
        site_url: String::new(),
    });
    let service = service.expect("The service did not start.");
    for (token, days) in [("old", 10), ("new", 30)] {
        let draft = SessionDraft {
            person_id: Uuid::new_v4(),
            token_hash: build_token_hash(token),
            expires_at: Utc::now() + Duration::days(days),
        };
        let saved = accounts.save_session(&draft).await;
        saved.expect("The session did not save.");
    }
    let old = build_headers("kilat_session=old");
    let cookie = build_new_cookie(&old, &service).await;
    let [(name, line)] = cookie.expect("The cookie is missing.");
    assert_eq!(name, SET_COOKIE);
    assert!(line.starts_with("kilat_session=old; ") && line.contains("Max-Age=2592000"));
    assert!(build_new_cookie(&old, &service).await.is_none());
    let new = build_headers("kilat_session=new");
    assert!(build_new_cookie(&new, &service).await.is_none());
}
