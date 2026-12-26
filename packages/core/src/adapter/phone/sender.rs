use std::time::Duration;

use async_trait::async_trait;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use chrono::Utc;
use reqwest::header::{AUTHORIZATION, CONTENT_ENCODING};
use reqwest::redirect::Policy;
use reqwest::{Client, StatusCode};
use ring::rand::SystemRandom;
use ring::signature::{EcdsaKeyPair, KeyPair, ECDSA_P256_SHA256_FIXED_SIGNING};
use serde_json::json;
use url::Url;

use super::crypt::close_text;
use crate::domain::error::DomainError;
use crate::domain::phone::{is_known_service, Phone, PhoneAnswer, PhoneMessage, PhoneSender};
use crate::domain::port::Result;

const LONGEST_WAIT: Duration = Duration::from_secs(10);
const LIFE_SECONDS: &str = "3600";
const PASS_HOURS: i64 = 12;

pub struct WebPhoneSender {
    carrier: Client,
    key: EcdsaKeyPair,
    public_key: String,
    owner: String,
    test_start: Option<String>,
}

fn build_error(text: impl Into<String>) -> DomainError {
    DomainError::Internal(anyhow::Error::msg(text.into()))
}

pub fn build_sender_key() -> Result<String> {
    let random = SystemRandom::new();
    let key = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &random);
    let key = key.map_err(|_| build_error("kilat could not make a key for the reminders."))?;
    Ok(URL_SAFE_NO_PAD.encode(key.as_ref()))
}

impl WebPhoneSender {
    pub fn build(key: &str, owner: &str) -> Result<Self> {
        let wrong = || build_error("The key for the reminders is not valid.");
        let bytes = URL_SAFE_NO_PAD.decode(key).map_err(|_| wrong())?;
        let signing = &ECDSA_P256_SHA256_FIXED_SIGNING;
        let key = EcdsaKeyPair::from_pkcs8(signing, &bytes, &SystemRandom::new());
        let key = key.map_err(|_| wrong())?;
        let carrier = Client::builder().redirect(Policy::none());
        let carrier = carrier.timeout(LONGEST_WAIT).build();
        Ok(Self {
            carrier: carrier.map_err(|error| DomainError::Internal(error.into()))?,
            public_key: URL_SAFE_NO_PAD.encode(key.public_key().as_ref()),
            key,
            owner: owner.to_string(),
            test_start: None,
        })
    }

    #[must_use]
    pub fn use_test_service(self, start: &str) -> Self {
        let test_start = Some(start.to_string()).filter(|start| !start.is_empty());
        Self { test_start, ..self }
    }

    fn build_pass(&self, address: &str) -> Option<String> {
        let service = Url::parse(address).ok()?.origin().ascii_serialization();
        let until = Utc::now() + chrono::Duration::hours(PASS_HOURS);
        let head = json!({ "typ": "JWT", "alg": "ES256" }).to_string();
        let body = json!({ "aud": service, "exp": until.timestamp(), "sub": self.owner });
        let encode = |text: &[u8]| URL_SAFE_NO_PAD.encode(text);
        let text = format!(
            "{}.{}",
            encode(head.as_bytes()),
            encode(body.to_string().as_bytes())
        );
        let sign = self.key.sign(&SystemRandom::new(), text.as_bytes()).ok()?;
        let key = &self.public_key;
        Some(format!("vapid t={text}.{}, k={key}", encode(sign.as_ref())))
    }
}

#[async_trait]
impl PhoneSender for WebPhoneSender {
    fn get_public_key(&self) -> &str {
        &self.public_key
    }

    fn can_reach(&self, address: &str) -> bool {
        let test_start = self.test_start.as_deref();
        is_known_service(address) || test_start.is_some_and(|start| address.starts_with(start))
    }

    async fn send_message(&self, phone: &Phone, message: &PhoneMessage) -> Result<PhoneAnswer> {
        if !self.can_reach(&phone.address) {
            return Ok(PhoneAnswer::Gone);
        }
        let text = serde_json::to_vec(message).map_err(|err| DomainError::Internal(err.into()))?;
        let Some(body) = close_text(phone, &text) else {
            return Ok(PhoneAnswer::Gone);
        };
        let pass = self.build_pass(&phone.address);
        let pass = pass.ok_or_else(|| build_error("kilat could not sign a reminder."))?;
        let request = self.carrier.post(&phone.address).body(body);
        let request = request
            .header(AUTHORIZATION, pass)
            .header(CONTENT_ENCODING, "aes128gcm")
            .header("TTL", LIFE_SECONDS)
            .header("Urgency", "high");
        let answer = request.send().await;
        let answer = answer.map_err(|error| DomainError::Internal(error.without_url().into()))?;
        match answer.status() {
            StatusCode::NOT_FOUND | StatusCode::GONE => Ok(PhoneAnswer::Gone),
            status if status.is_success() => Ok(PhoneAnswer::Sent),
            status => Err(build_error(format!(
                "The push service answered with the code {status}."
            ))),
        }
    }
}

#[cfg(test)]
#[path = "sender_tests.rs"]
mod tests;
