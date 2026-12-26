use anyhow::anyhow;
use async_trait::async_trait;
use uuid::Uuid;

use super::{lock, MemoryAccountRepository};
use crate::domain::error::DomainError;
use crate::domain::phone::{Phone, PhoneAnswer, PhoneMessage, PhoneRepository, PhoneSender};
use crate::domain::port::Result;

const TEST_SERVICE: &str = "https://phones.test/";

impl MemoryAccountRepository {
    pub fn list_messages(&self) -> Vec<(String, PhoneMessage)> {
        lock(&self.messages).clone()
    }
}

#[async_trait]
impl PhoneSender for MemoryAccountRepository {
    fn get_public_key(&self) -> &'static str {
        "public"
    }

    fn can_reach(&self, address: &str) -> bool {
        address.starts_with(TEST_SERVICE)
    }

    async fn send_message(&self, phone: &Phone, message: &PhoneMessage) -> Result<PhoneAnswer> {
        if phone.address.ends_with("gone") {
            return Ok(PhoneAnswer::Gone);
        }
        if phone.address.ends_with("silent") {
            let error = anyhow!("The push service did not answer.");
            return Err(DomainError::Internal(error));
        }
        lock(&self.messages).push((phone.address.clone(), message.clone()));
        Ok(PhoneAnswer::Sent)
    }
}

#[async_trait]
impl PhoneRepository for MemoryAccountRepository {
    async fn save_phone(&self, session: &str, phone: &Phone) -> Result<()> {
        let mut phones = lock(&self.phones);
        phones.retain(|_, row| row.address != phone.address);
        phones.insert(session.to_string(), phone.clone());
        Ok(())
    }

    async fn find_phone(&self, session: &str) -> Result<Option<Phone>> {
        Ok(lock(&self.phones).get(session).cloned())
    }

    async fn delete_session_phone(&self, session: &str) -> Result<()> {
        lock(&self.phones).remove(session);
        Ok(())
    }

    async fn delete_phone(&self, address: &str) -> Result<()> {
        lock(&self.phones).retain(|_, row| row.address != address);
        Ok(())
    }

    async fn list_phones(&self, person_id: Uuid) -> Result<Vec<Phone>> {
        let phones = lock(&self.phones).clone();
        let mut own: Vec<_> = phones
            .into_iter()
            .filter(|(session, _)| self.find_session_person(session) == Some(person_id))
            .collect();
        own.sort_by(|first, second| first.1.address.cmp(&second.1.address));
        Ok(own.into_iter().map(|(_, phone)| phone).collect())
    }

    async fn save_sender_key(&self, key: &str) -> Result<String> {
        Ok(key.to_string())
    }
}
