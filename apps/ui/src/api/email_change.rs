use crate::api::account_types::Credentials;
use crate::api::account_types::EmailRequest;
use crate::api::account_types::LinkRequest;
use crate::api::account_types::Person;
use crate::api::client::send_json;
use crate::api::client::send_quiet;
use crate::api::client::ApiError;

pub async fn send_email_change(email: String, password: String) -> Result<(), ApiError> {
    send_quiet("/account/new-email", &Credentials { email, password }).await
}

pub async fn save_new_email(token: String) -> Result<Person, ApiError> {
    send_json("/account/new-email/saved", &LinkRequest { token }).await
}

pub async fn send_password_link(email: String) -> Result<(), ApiError> {
    send_quiet("/account/reset", &EmailRequest { email }).await
}
