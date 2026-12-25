use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::entity::Tenant;
use super::error::DomainError;
use super::mail_choice::MailChoices;
use super::removed_brand::find_oldest_removal;
use super::validation::validate_email;

const MIN_PASSWORD_LENGTH: usize = 10;
const MAX_PASSWORD_LENGTH: usize = 200;

#[derive(Clone, Deserialize, utoipa::ToSchema)]
pub struct Credentials {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Person {
    pub id: Uuid,
    pub email: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    #[serde(default)]
    pub confirmed_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing)]
    pub mails: MailChoices,
    #[serde(default, skip_serializing)]
    pub is_unopened: bool,
    #[serde(default, skip_serializing)]
    pub left_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

impl Person {
    pub fn is_confirmed(&self) -> bool {
        self.confirmed_at.is_some()
    }

    pub fn is_gone(&self, now: DateTime<Utc>) -> bool {
        let left_at = self.left_at;
        left_at.is_some_and(|left_at| left_at <= find_oldest_removal(now))
    }
}

#[derive(Clone)]
pub struct AccountDraft {
    pub email: String,
    pub password_hash: String,
}

#[derive(Debug, Clone)]
pub struct SessionDraft {
    pub person_id: Uuid,
    pub token_hash: String,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemberRole {
    #[default]
    Owner,
    Editor,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SignedIn {
    pub person: Person,
    pub tenant: Tenant,
    pub role: MemberRole,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EmailLinkKind {
    Confirm,
    Reset,
}

#[derive(Debug, Clone)]
pub struct EmailLinkDraft {
    pub person_id: Uuid,
    pub kind: EmailLinkKind,
    pub token_hash: String,
    pub expires_at: DateTime<Utc>,
}

pub fn build_email_key(email: &str) -> String {
    email.trim().to_lowercase()
}

pub fn validate_password(password: &str) -> Result<(), DomainError> {
    let length = password.chars().count();
    if length < MIN_PASSWORD_LENGTH {
        return Err(DomainError::InvalidInput(format!(
            "The password has {length} characters. Use at least {MIN_PASSWORD_LENGTH}."
        )));
    }
    if length > MAX_PASSWORD_LENGTH {
        return Err(DomainError::InvalidInput(format!(
            "The password has {length} characters. Use {MAX_PASSWORD_LENGTH} or fewer."
        )));
    }
    Ok(())
}

pub fn validate_credentials(credentials: &Credentials) -> Result<Credentials, DomainError> {
    let email = build_email_key(&credentials.email);
    validate_email(&email)?;
    validate_password(&credentials.password)?;
    Ok(Credentials {
        email,
        password: credentials.password.clone(),
    })
}

#[cfg(test)]
#[path = "account_tests.rs"]
mod tests;
