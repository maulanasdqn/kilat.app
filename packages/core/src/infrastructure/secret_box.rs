use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;
use rand::Rng;
use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, CHACHA20_POLY1305, NONCE_LEN};

use crate::domain::error::DomainError;

const KEY_BYTES: usize = 32;
const BAD_KEY: &str = "BLOG_KEY must be 32 bytes in base64. Run: openssl rand -base64 32";
const BAD_TEXT: &str = "kilat cannot open this secret. BLOG_KEY is not the key that closed it.";

pub struct SecretBox {
    key: LessSafeKey,
}

impl SecretBox {
    pub fn new(key: &str) -> Result<Self, DomainError> {
        let build_error = || DomainError::InvalidInput(BAD_KEY.to_string());
        let bytes = STANDARD.decode(key.trim()).map_err(|_| build_error())?;
        if bytes.len() != KEY_BYTES {
            return Err(build_error());
        }
        let key = UnboundKey::new(&CHACHA20_POLY1305, &bytes).map_err(|_| build_error())?;
        Ok(Self {
            key: LessSafeKey::new(key),
        })
    }

    pub fn close(&self, text: &str, owner: &str) -> Result<String, DomainError> {
        let start: [u8; NONCE_LEN] = rand::rng().random();
        let nonce = Nonce::assume_unique_for_key(start);
        let mut bytes = text.as_bytes().to_vec();
        self.key
            .seal_in_place_append_tag(nonce, Aad::from(owner.as_bytes()), &mut bytes)
            .map_err(|_| DomainError::Internal(anyhow::anyhow!(BAD_TEXT)))?;
        Ok(URL_SAFE_NO_PAD.encode([start.as_slice(), &bytes].concat()))
    }

    pub fn open(&self, secret: &str, owner: &str) -> Result<String, DomainError> {
        self.read(secret, owner)
            .ok_or_else(|| DomainError::Internal(anyhow::anyhow!(BAD_TEXT)))
    }

    fn read(&self, secret: &str, owner: &str) -> Option<String> {
        let bytes = URL_SAFE_NO_PAD.decode(secret).ok()?;
        let (start, rest) = bytes.split_at_checked(NONCE_LEN)?;
        let nonce = Nonce::try_assume_unique_for_key(start).ok()?;
        let mut rest = rest.to_vec();
        let owner = Aad::from(owner.as_bytes());
        let text = self.key.open_in_place(nonce, owner, &mut rest).ok()?;
        String::from_utf8(text.to_vec()).ok()
    }
}

#[cfg(test)]
#[path = "secret_box_tests.rs"]
mod tests;
