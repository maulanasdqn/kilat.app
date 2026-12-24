use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use tokio::sync::Semaphore;

use super::old_password::{is_old_match, split_old_hash};
use crate::domain::error::DomainError;
use crate::domain::port::Result;

const PARALLEL_HASHES: usize = 4;
const EMPTY_ACCOUNT_PASSWORD: &str = "no account has this password";

pub struct PasswordVault {
    permits: Semaphore,
    spare_hash: String,
}

fn map_hash_error(err: impl std::fmt::Display) -> DomainError {
    DomainError::Internal(anyhow::anyhow!("The password hash failed: {err}."))
}

fn build_hash(password: &str) -> Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map_err(map_hash_error)?;
    Ok(hash.to_string())
}

fn is_match(password: &str, hash: &str) -> bool {
    if let Some((salt, key)) = split_old_hash(hash) {
        return is_old_match(password, (salt, &key));
    }
    PasswordHash::new(hash).is_ok_and(|parsed| {
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok()
    })
}

impl PasswordVault {
    pub fn build() -> Result<Self> {
        Ok(Self {
            permits: Semaphore::new(PARALLEL_HASHES),
            spare_hash: build_hash(EMPTY_ACCOUNT_PASSWORD)?,
        })
    }

    pub async fn build_password_hash(&self, password: &str) -> Result<String> {
        let _permit = self.permits.acquire().await.map_err(map_hash_error)?;
        let password = password.to_string();
        tokio::task::spawn_blocking(move || build_hash(&password))
            .await
            .map_err(map_hash_error)?
    }

    pub async fn is_password_match(&self, password: &str, hash: Option<&str>) -> Result<bool> {
        let _permit = self.permits.acquire().await.map_err(map_hash_error)?;
        let password = password.to_string();
        let has_account = hash.is_some();
        let hash = hash.unwrap_or(&self.spare_hash).to_string();
        let is_same = tokio::task::spawn_blocking(move || is_match(&password, &hash))
            .await
            .map_err(map_hash_error)?;
        Ok(has_account && is_same)
    }
}

#[cfg(test)]
#[path = "password_vault_tests.rs"]
mod tests;
