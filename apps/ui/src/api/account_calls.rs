use serde_json::json;

use crate::api::account_types::EmailRequest;
use crate::api::account_types::Person;
use crate::api::client::send_json;
use crate::api::client::send_quiet;
use crate::api::client::ApiError;

pub async fn send_confirm_link() -> Result<(), ApiError> {
    send_quiet("/account/confirmation/email", &json!({})).await
}

pub async fn update_email(email: String) -> Result<Person, ApiError> {
    send_json("/account/email", &EmailRequest { email }).await
}
