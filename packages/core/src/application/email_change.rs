use chrono::{Duration, Utc};
use uuid::Uuid;

use super::account_service::{map_used_email, AccountService};
use super::billing_service::BillingService;
use super::email_change_mail::{build_new_email_mail, build_old_email_mail, build_used_email_mail};
use crate::domain::account::{build_email_key, Credentials, Person};
use crate::domain::email_change::{NewEmailDraft, SavedEmail};
use crate::domain::error::DomainError;
use crate::domain::port::Result;
use crate::domain::validation::validate_email;
use crate::infrastructure::secret_token::{build_secret_token, build_token_hash};

const LINK_DAYS: i64 = 1;
const WRONG_PASSWORD: &str = "This is not your password. Try again, or set a new one.";
const SAME_EMAIL: &str = "You log in with this email now. Write a different one.";
const OLD_LINK: &str =
    "This link is old, or it is for a different account. Ask for a new link in Settings.";

impl AccountService {
    pub async fn validate_owner(&self, person: &Person, password: &str) -> Result<()> {
        let hash = Some(person.password_hash.as_str());
        if self.vault.is_password_match(password, hash).await? {
            return Ok(());
        }
        Err(DomainError::InvalidInput(WRONG_PASSWORD.to_string()))
    }

    pub async fn send_email_change(&self, person: &Person, wanted: &Credentials) -> Result<()> {
        let email = build_email_key(&wanted.email);
        validate_email(&email)?;
        if email == person.email {
            return Err(DomainError::InvalidInput(SAME_EMAIL.to_string()));
        }
        self.validate_owner(person, &wanted.password).await?;
        if self.ports.accounts.find_person(&email).await?.is_some() {
            let link = self.build_page_link("/log-in");
            return self.send_mail(&build_used_email_mail(&email, &link)).await;
        }
        let token = build_secret_token();
        let draft = NewEmailDraft {
            person_id: person.id,
            token_hash: build_token_hash(&token),
            expires_at: Utc::now() + Duration::days(LINK_DAYS),
            email,
        };
        self.ports.accounts.save_new_email(&draft).await?;
        let link = self.build_page_link(&format!("/new-email?token={token}"));
        let mail = build_new_email_mail(&draft.email, &link);
        self.send_mail(&mail).await
    }

    pub async fn accept_new_email(
        &self,
        (person_id, token): (Uuid, &str),
        support: Option<&str>,
    ) -> Result<SavedEmail> {
        let hash = build_token_hash(token);
        let saved = self.ports.accounts.use_new_email(person_id, &hash).await;
        let saved = saved.map_err(map_used_email)?;
        let saved = saved.ok_or_else(|| DomainError::InvalidInput(OLD_LINK.to_string()))?;
        let mail = build_old_email_mail(&saved.old_email, support);
        if let Err(error) = self.send_mail(&mail).await {
            tracing::warn!(%error, "Did not tell the old email about the new one.");
        }
        Ok(saved)
    }
}

impl BillingService {
    pub async fn save_bill_email(&self, workspace_id: Uuid, email: &str) -> Result<()> {
        match self.subscriptions.find_customer(workspace_id).await? {
            Some(customer_id) => self.provider.save_bill_email(&customer_id, email).await,
            None => Ok(()),
        }
    }
}
