use chrono::Utc;
use uuid::Uuid;

use super::account_service::{AccountService, OpenSession};
use super::second_step::build_refusal;
use crate::domain::account::{build_email_key, Credentials, Person};
use crate::domain::error::DomainError;
use crate::domain::port::Result;
use crate::domain::second_step::{OwnerProof, SecondStep};
use crate::infrastructure::login_code::find_code_turn;
use crate::infrastructure::secret_box::SecretBox;
use crate::infrastructure::spare_code::build_spare_hash;

const CODE_LENGTH: usize = 6;
const WRONG_CODE: &str = "This code is not right. Type the one that you see now";
const USED_CODE: &str = "You used this code before. Wait for the next one in your app";
const WRONG_SPARE: &str = "This backup code is not right, or you used it before";
const MISSING_KEY: &str = "BLOG_KEY is not set. kilat cannot save the secret of a code app.";

fn find_digits(code: &str) -> Option<String> {
    let digits: String = code
        .chars()
        .filter(|letter| !letter.is_whitespace())
        .collect();
    let is_code = digits.len() == CODE_LENGTH && digits.bytes().all(|byte| byte.is_ascii_digit());
    is_code.then_some(digits)
}

impl AccountService {
    #[must_use]
    pub fn use_secrets(mut self, secrets: Option<SecretBox>) -> Self {
        self.secrets = secrets;
        self
    }

    pub(super) fn get_secrets(&self) -> Result<&SecretBox> {
        let secrets = self.secrets.as_ref();
        secrets.ok_or_else(|| DomainError::NotConfigured(MISSING_KEY.to_string()))
    }

    pub async fn open_session(&self, credentials: &Credentials) -> Result<OpenSession> {
        self.open_coded_session(credentials, None).await
    }

    pub async fn open_coded_session(
        &self,
        credentials: &Credentials,
        code: Option<&str>,
    ) -> Result<OpenSession> {
        let email = build_email_key(&credentials.email);
        let found = self.find_known(&email).await?;
        let hash = found.as_ref().map(|person| person.password_hash.as_str());
        let password = &credentials.password;
        let is_match = self.vault.is_password_match(password, hash).await?;
        let person = found.filter(|_| is_match);
        let person = person.ok_or(DomainError::WrongCredentials)?;
        if let Some(step) = self.find_step(person.id).await? {
            self.use_code((person.id, &step), code).await?;
        }
        self.create_session(person).await
    }

    pub(super) async fn find_step(&self, person_id: Uuid) -> Result<Option<SecondStep>> {
        let step = self.ports.accounts.find_second_step(person_id).await?;
        Ok(step.filter(|step| step.started_at.is_some()))
    }

    pub(super) async fn validate_proof(&self, person: &Person, proof: &OwnerProof) -> Result<()> {
        if let Some(step) = self.find_step(person.id).await? {
            let code = proof.code.as_deref();
            return self.use_code((person.id, &step), code).await;
        }
        let password = proof.password.as_deref().unwrap_or_default();
        self.validate_owner(person, password).await
    }

    async fn use_code(
        &self,
        (person_id, step): (Uuid, &SecondStep),
        code: Option<&str>,
    ) -> Result<()> {
        let code = code.map(str::trim).filter(|code| !code.is_empty());
        let code = code.ok_or(DomainError::CodeMissing)?;
        let accounts = &self.ports.accounts;
        if find_digits(code).is_none() {
            let hash = build_spare_hash(person_id, code);
            let is_taken = accounts.take_spare_code(person_id, &hash).await?;
            return is_taken.then_some(()).ok_or(build_refusal(WRONG_SPARE));
        }
        let secret = step.secret.as_deref().unwrap_or_default();
        let turn = self.find_turn((person_id, secret), code)?;
        let is_taken = accounts.take_step_turn(person_id, turn).await?;
        is_taken.then_some(()).ok_or(build_refusal(USED_CODE))
    }

    pub(super) fn find_turn(&self, (person_id, secret): (Uuid, &str), code: &str) -> Result<i64> {
        let digits = find_digits(code).ok_or_else(|| build_refusal(WRONG_CODE))?;
        let key = self.get_secrets()?.open(secret, &person_id.to_string())?;
        find_code_turn(&key, &digits, Utc::now()).ok_or(build_refusal(WRONG_CODE))
    }
}
