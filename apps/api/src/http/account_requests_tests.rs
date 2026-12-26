use serde_json::json;

use super::*;
use crate::http::valid_json::read_valid_body;

#[test]
fn read_login_without_code() {
    let body = json!({ "email": "a@kilat.app", "password": "secret" });
    let request: LogInRequest = read_valid_body(body).unwrap();
    assert!(request.code.is_none());
    assert_eq!(request.to_credentials().email, "a@kilat.app");
}

#[test]
fn read_login_with_code() {
    let body = json!({ "email": "a@kilat.app", "password": "secret", "code": "123456" });
    let request: LogInRequest = read_valid_body(body).unwrap();
    assert_eq!(request.code.as_deref(), Some("123456"));
}

#[test]
fn reject_empty_password() {
    let body = json!({ "email": "a@kilat.app", "password": "" });
    assert!(read_valid_body::<LogInRequest>(body).is_err());
}

#[test]
fn reject_short_password() {
    let body = json!({ "token": "abc", "password": "short" });
    assert!(read_valid_body::<NewPasswordRequest>(body).is_err());
}

#[test]
fn read_long_new_password() {
    let body = json!({ "token": "abc", "password": "long enough words" });
    assert!(read_valid_body::<NewPasswordRequest>(body).is_ok());
}

#[test]
fn reject_empty_token() {
    assert!(read_valid_body::<LinkRequest>(json!({ "token": "" })).is_err());
}
