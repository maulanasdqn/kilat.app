use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use url::Url;
use uuid::Uuid;

use super::error::DomainError;
use super::port::Result;

const LONGEST_ADDRESS: usize = 1_000;
const KNOWN_HOSTS: [&str; 4] = [
    "fcm.googleapis.com",
    "push.services.mozilla.com",
    "push.apple.com",
    "notify.windows.com",
];
const BAD_PHONE: &str = "kilat cannot send reminders to this browser.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct Phone {
    pub address: String,
    pub public_key: String,
    pub secret: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PhoneMessage {
    pub title: String,
    pub text: String,
    pub path: String,
    pub tag: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhoneAnswer {
    Sent,
    Gone,
}

#[async_trait]
pub trait PhoneRepository: Send + Sync {
    async fn save_phone(&self, session: &str, phone: &Phone) -> Result<()>;
    async fn find_phone(&self, session: &str) -> Result<Option<Phone>>;
    async fn delete_session_phone(&self, session: &str) -> Result<()>;
    async fn delete_phone(&self, address: &str) -> Result<()>;
    async fn list_phones(&self, person_id: Uuid) -> Result<Vec<Phone>>;
    async fn save_sender_key(&self, key: &str) -> Result<String>;
}

#[async_trait]
pub trait PhoneSender: Send + Sync {
    fn get_public_key(&self) -> &str;
    fn can_reach(&self, address: &str) -> bool;
    async fn send_message(&self, phone: &Phone, message: &PhoneMessage) -> Result<PhoneAnswer>;
}

pub fn is_known_service(address: &str) -> bool {
    let Ok(url) = Url::parse(address) else {
        return false;
    };
    let host = url.host_str().unwrap_or_default();
    let is_known = |known: &str| {
        let start = host.strip_suffix(known);
        start.is_some_and(|start| start.is_empty() || start.ends_with('.'))
    };
    let is_plain = url.port().is_none() && url.username().is_empty();
    url.scheme() == "https" && is_plain && KNOWN_HOSTS.iter().any(|known| is_known(known))
}

impl Phone {
    pub fn validate(&self, sender: &dyn PhoneSender) -> Result<()> {
        let is_short = self.address.len() <= LONGEST_ADDRESS;
        if is_short && sender.can_reach(&self.address) {
            return Ok(());
        }
        Err(DomainError::InvalidInput(BAD_PHONE.to_string()))
    }
}

#[cfg(test)]
#[path = "phone_tests.rs"]
mod tests;
