use async_trait::async_trait;
use chrono::Utc;
use uuid::Uuid;

use super::{lock, MemoryAccountRepository};
use crate::domain::account::SessionDraft;
use crate::domain::device::{Device, DeviceRepository};
use crate::domain::port::Result;

impl MemoryAccountRepository {
    fn build_device(&self, session: &SessionDraft) -> Device {
        let mut devices = lock(&self.devices);
        let key = session.token_hash.clone();
        let (id, name) = devices.entry(key).or_insert((Uuid::new_v4(), None));
        Device {
            id: *id,
            name: name.clone(),
            is_this: false,
            seen_at: Utc::now(),
        }
    }

    fn list_logins(&self, session: &str) -> Vec<(String, Device)> {
        let person_id = self.find_session_person(session);
        let sessions = lock(&self.sessions).clone();
        let own = sessions
            .iter()
            .filter(|row| Some(row.person_id) == person_id);
        own.map(|row| {
            let is_this = row.token_hash == session;
            let device = self.build_device(row);
            (row.token_hash.clone(), Device { is_this, ..device })
        })
        .collect()
    }

    fn delete_logins(&self, session: &str, is_old: impl Fn(&Device) -> bool) {
        for (hash, device) in self.list_logins(session) {
            if !device.is_this && is_old(&device) {
                lock(&self.sessions).retain(|row| row.token_hash != hash);
                lock(&self.phones).remove(&hash);
            }
        }
    }
}

#[async_trait]
impl DeviceRepository for MemoryAccountRepository {
    async fn save_device(&self, session: &str, name: &str) -> Result<()> {
        let mut devices = lock(&self.devices);
        let row = devices.entry(session.to_string());
        row.or_insert((Uuid::new_v4(), None)).1 = Some(name.to_string());
        Ok(())
    }

    async fn list_devices(&self, session: &str) -> Result<Vec<Device>> {
        let mut rows = self.list_logins(session);
        rows.sort_by_key(|(_, device)| !device.is_this);
        Ok(rows.into_iter().map(|(_, device)| device).collect())
    }

    async fn delete_device(&self, session: &str, id: Uuid) -> Result<()> {
        self.delete_logins(session, |device| device.id == id);
        Ok(())
    }

    async fn delete_other_devices(&self, session: &str) -> Result<()> {
        self.delete_logins(session, |_| true);
        Ok(())
    }
}
