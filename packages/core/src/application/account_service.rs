use std::sync::Arc;

use chrono::{Duration, Utc};
use uuid::Uuid;

use super::account_mail::{build_link_mail, build_note_mail, get_link_path};
use crate::domain::account::{
    build_email_key, validate_credentials, validate_password, AccountDraft, Credentials,
    EmailLinkDraft, EmailLinkKind, Person, SessionDraft, SignedIn,
};
use crate::domain::account_port::AccountRepository;
use crate::domain::error::DomainError;
use crate::domain::mail_port::{Mail, Mailer};
use crate::domain::port::Result;
use crate::domain::validation::validate_email;
use crate::infrastructure::password_vault::PasswordVault;
use crate::infrastructure::secret_token::{build_secret_token, build_token_hash};

pub const SESSION_DAYS: i64 = 30;
const CONFIRM_DAYS: i64 = 7;
const RESET_HOURS: i64 = 1;
const OLD_LINK: &str = "This link is old or was used before. Ask for a new link.";
const OTHER_LINK: &str = "This link is for a different account. Log in with that email first.";
const EMAIL_IS_CONFIRMED: &str = "You confirmed this email. Ask us to change it.";
const EMAIL_IN_USE: &str = "This email has an account. Log in with it, or use a different email.";

pub struct AccountPorts {
    pub accounts: Arc<dyn AccountRepository>,
    pub mailer: Arc<dyn Mailer>,
    pub site_url: String,
}

pub struct AccountService {
    pub(super) ports: AccountPorts,
    pub(super) vault: PasswordVault,
}

pub struct OpenSession {
    pub token: String,
    pub person: Person,
}

fn get_link_life(kind: EmailLinkKind) -> Duration {
    match kind {
        EmailLinkKind::Confirm => Duration::days(CONFIRM_DAYS),
        EmailLinkKind::Reset => Duration::hours(RESET_HOURS),
    }
}

pub(super) fn map_used_email(error: DomainError) -> DomainError {
    match error {
        DomainError::AlreadyExists(_) => DomainError::AlreadyExists(EMAIL_IN_USE.to_string()),
        other => other,
    }
}

impl AccountService {
    pub fn build(ports: AccountPorts) -> Result<Self> {
        Ok(Self {
            ports,
            vault: PasswordVault::build()?,
        })
    }

    pub async fn create_account(&self, credentials: &Credentials) -> Result<OpenSession> {
        let checked = validate_credentials(credentials)?;
        let draft = AccountDraft {
            password_hash: self.vault.build_password_hash(&checked.password).await?,
            email: checked.email,
        };
        let created = self.ports.accounts.create_account(&draft).await;
        let person = created.map_err(map_used_email)?;
        if let Err(err) = self.send_link(&person, EmailLinkKind::Confirm).await {
            tracing::warn!(error = %err, "Did not send the confirmation email.");
        }
        self.create_session(person).await
    }

    pub async fn open_session(&self, credentials: &Credentials) -> Result<OpenSession> {
        let email = build_email_key(&credentials.email);
        let found = self.ports.accounts.find_person(&email).await?;
        let hash = found.as_ref().map(|person| person.password_hash.as_str());
        let is_match = self
            .vault
            .is_password_match(&credentials.password, hash)
            .await?;
        match found {
            Some(person) if is_match => self.create_session(person).await,
            _ => Err(DomainError::WrongCredentials),
        }
    }

    pub async fn find_session(&self, token: &str) -> Result<Option<SignedIn>> {
        self.ports
            .accounts
            .find_session(&build_token_hash(token))
            .await
    }

    pub async fn update_session(&self, token: &str) -> Result<bool> {
        let expires_at = Utc::now() + Duration::days(SESSION_DAYS);
        self.ports
            .accounts
            .update_session(&build_token_hash(token), expires_at)
            .await
    }

    pub async fn delete_session(&self, token: &str) -> Result<()> {
        let accounts = &self.ports.accounts;
        accounts.delete_session(&build_token_hash(token)).await
    }

    pub async fn send_note(&self, to: &str, text: &str) -> Result<()> {
        self.send_mail(&build_note_mail(to, text)).await
    }

    pub async fn send_mail(&self, mail: &Mail) -> Result<()> {
        self.ports.mailer.send_mail(mail).await
    }

    pub fn build_page_link(&self, path: &str) -> String {
        let base = self.ports.site_url.trim_end_matches('/');
        format!("{base}{path}")
    }

    pub async fn send_link(&self, person: &Person, kind: EmailLinkKind) -> Result<()> {
        let token = build_secret_token();
        let draft = EmailLinkDraft {
            person_id: person.id,
            kind,
            token_hash: build_token_hash(&token),
            expires_at: Utc::now() + get_link_life(kind),
        };
        self.ports.accounts.save_email_link(&draft).await?;
        let link = self.build_page_link(&format!("{}?token={token}", get_link_path(kind)));
        let mail = build_link_mail(kind, &person.email, &link);
        self.send_mail(&mail).await
    }

    pub async fn send_reset(&self, email: &str) -> Result<()> {
        let found = self
            .ports
            .accounts
            .find_person(&build_email_key(email))
            .await?;
        match found {
            Some(person) => self.send_link(&person, EmailLinkKind::Reset).await,
            None => Ok(()),
        }
    }

    pub async fn update_email(&self, person: &Person, email: &str) -> Result<Person> {
        if person.is_confirmed() {
            return Err(DomainError::InvalidInput(EMAIL_IS_CONFIRMED.to_string()));
        }
        let email = build_email_key(email);
        validate_email(&email)?;
        let saved = self.ports.accounts.save_email(person.id, &email).await;
        let person = saved.map_err(map_used_email)?;
        self.send_link(&person, EmailLinkKind::Confirm).await?;
        Ok(person)
    }

    pub async fn accept_email(&self, person_id: Uuid, token: &str) -> Result<()> {
        let owner_id = self.take_link(EmailLinkKind::Confirm, token).await?;
        if owner_id != person_id {
            return Err(DomainError::InvalidInput(OTHER_LINK.to_string()));
        }
        self.ports.accounts.save_confirmation(person_id).await
    }

    pub async fn save_new_password(&self, token: &str, password: &str) -> Result<()> {
        validate_password(password)?;
        let person_id = self.take_link(EmailLinkKind::Reset, token).await?;
        let hash = self.vault.build_password_hash(password).await?;
        self.ports.accounts.save_password(person_id, &hash).await?;
        self.ports.accounts.save_confirmation(person_id).await
    }

    async fn take_link(&self, kind: EmailLinkKind, token: &str) -> Result<Uuid> {
        let found = self
            .ports
            .accounts
            .take_email_link(kind, &build_token_hash(token))
            .await?;
        found.ok_or_else(|| DomainError::InvalidInput(OLD_LINK.to_string()))
    }

    async fn create_session(&self, person: Person) -> Result<OpenSession> {
        let token = build_secret_token();
        let draft = SessionDraft {
            person_id: person.id,
            token_hash: build_token_hash(&token),
            expires_at: Utc::now() + Duration::days(SESSION_DAYS),
        };
        self.ports.accounts.save_session(&draft).await?;
        Ok(OpenSession { token, person })
    }
}
