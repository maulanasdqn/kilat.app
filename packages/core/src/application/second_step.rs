use chrono::{DateTime, Utc};
use url::form_urlencoded::byte_serialize;
use uuid::Uuid;

use super::account_service::AccountService;
use super::second_step_mail::{build_step_mail, StepNews};
use crate::domain::account::Person;
use crate::domain::error::DomainError;
use crate::domain::port::Result;
use crate::domain::second_step::{OwnerProof, StepStart};
use crate::infrastructure::login_code::build_code_key;
use crate::infrastructure::spare_code::{build_spare_codes, build_spare_hash};

const OLD_KEY: &str = "This key is old. Load the page again to get a new one";
const IS_OFF: &str = "The second step is off now. Load the page again";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepState {
    pub is_open: bool,
    pub started_at: Option<DateTime<Utc>>,
    pub spare_codes: usize,
    pub has_key: bool,
    pub is_lost: bool,
}

pub struct StepKey {
    pub key: String,
    pub address: String,
    pub has_old_key: bool,
}

fn build_app_address(email: &str, key: &str) -> String {
    let email: String = byte_serialize(email.as_bytes()).collect();
    format!("otpauth://totp/kilat:{email}?secret={key}&issuer=kilat")
}

pub(super) fn build_refusal(text: &str) -> DomainError {
    DomainError::InvalidInput(text.to_string())
}

fn build_hashes(person_id: Uuid, codes: &[String]) -> Vec<String> {
    let hashes = codes.iter().map(|code| build_spare_hash(person_id, code));
    hashes.collect()
}

impl AccountService {
    pub async fn load_step(&self, person_id: Uuid) -> Result<StepState> {
        let step = self.ports.accounts.find_second_step(person_id).await?;
        let step = step.unwrap_or_default();
        Ok(StepState {
            is_open: self.secrets.is_some(),
            started_at: step.started_at,
            spare_codes: step.spare_codes.len(),
            is_lost: step.is_lost,
            has_key: step.find_fresh_secret(Utc::now()).is_some(),
        })
    }

    pub async fn hide_lost_step(&self, person_id: Uuid) -> Result<()> {
        self.ports.accounts.hide_lost_step(person_id).await
    }

    pub async fn build_step_key(&self, person: &Person, proof: &OwnerProof) -> Result<StepKey> {
        self.validate_proof(person, proof).await?;
        let (accounts, secrets) = (&self.ports.accounts, self.get_secrets()?);
        let owner = person.id.to_string();
        let step = accounts.find_second_step(person.id).await?;
        let step = step.unwrap_or_default();
        let fresh = step.find_fresh_secret(Utc::now());
        let key = if let Some(secret) = fresh {
            secrets.open(secret, &owner)?
        } else {
            let key = build_code_key();
            let secret = secrets.close(&key, &owner)?;
            accounts.save_next_secret(person.id, &secret).await?;
            key
        };
        Ok(StepKey {
            address: build_app_address(&person.email, &key),
            key,
            has_old_key: fresh.is_none() && step.next_secret.is_some(),
        })
    }

    pub async fn start_step(&self, person: &Person, code: &str) -> Result<Vec<String>> {
        let accounts = &self.ports.accounts;
        let step = accounts.find_second_step(person.id).await?;
        let step = step.unwrap_or_default();
        let secret = step.next_secret.ok_or_else(|| build_refusal(OLD_KEY))?;
        let turn = self.find_turn((person.id, &secret), code)?;
        let is_move = step.started_at.is_some();
        let codes = if is_move {
            Vec::new()
        } else {
            build_spare_codes()
        };
        let spare_codes = if is_move {
            step.spare_codes
        } else {
            build_hashes(person.id, &codes)
        };
        let start = StepStart {
            secret,
            turn,
            spare_codes,
        };
        if !accounts.start_next_secret(person.id, &start).await? {
            return Err(build_refusal(OLD_KEY));
        }
        let news = if is_move {
            StepNews::Phone
        } else {
            StepNews::On
        };
        self.send_step_mail(&person.email, news).await;
        Ok(codes)
    }

    pub async fn build_codes(&self, person: &Person, proof: &OwnerProof) -> Result<Vec<String>> {
        self.validate_proof(person, proof).await?;
        let codes = build_spare_codes();
        let hashes = build_hashes(person.id, &codes);
        let accounts = &self.ports.accounts;
        if !accounts.save_spare_codes(person.id, &hashes).await? {
            return Err(build_refusal(IS_OFF));
        }
        self.send_step_mail(&person.email, StepNews::Codes).await;
        Ok(codes)
    }

    pub async fn stop_step(&self, person: &Person, proof: &OwnerProof) -> Result<()> {
        self.validate_proof(person, proof).await?;
        self.ports.accounts.delete_second_step(person.id).await?;
        self.send_step_mail(&person.email, StepNews::Off).await;
        Ok(())
    }

    async fn send_step_mail(&self, email: &str, news: StepNews) {
        let link = self.build_page_link("/reset-password");
        let mail = build_step_mail((email, &link), news);
        if let Err(error) = self.send_mail(&mail).await {
            tracing::warn!(%error, "Did not send the email about the second step.");
        }
    }
}
