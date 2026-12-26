use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::account::{AccountDraft, EmailLinkDraft, EmailLinkKind, Person, SessionDraft, SignedIn};
use super::email_change::EmailChangeRepository;
use super::left_account::LeftAccountRepository;
use super::port::Result;
use super::second_step::SecondStepRepository;
use super::team::TeamRepository;

#[async_trait]
pub trait AccountRepository:
    EmailChangeRepository + LeftAccountRepository + SecondStepRepository + TeamRepository
{
    async fn create_account(&self, draft: &AccountDraft) -> Result<Person>;
    async fn find_person(&self, email: &str) -> Result<Option<Person>>;
    async fn save_session(&self, draft: &SessionDraft) -> Result<()>;
    async fn find_session(&self, token_hash: &str) -> Result<Option<SignedIn>>;
    async fn update_session(&self, token_hash: &str, expires_at: DateTime<Utc>) -> Result<bool>;
    async fn delete_session(&self, token_hash: &str) -> Result<()>;
    async fn save_password(&self, person_id: Uuid, password_hash: &str) -> Result<()>;
    async fn save_confirmation(&self, person_id: Uuid) -> Result<()>;
    async fn save_email(&self, person_id: Uuid, email: &str) -> Result<Person>;
    async fn save_email_link(&self, draft: &EmailLinkDraft) -> Result<()>;
    async fn take_email_link(&self, kind: EmailLinkKind, token_hash: &str) -> Result<Option<Uuid>>;
}
