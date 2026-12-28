use async_trait::async_trait;
use uuid::Uuid;

use super::{lock, MemoryFolderRepository};
use crate::domain::card_event::{CardEvent, CardEventRepository};
use crate::domain::port::Result;

impl MemoryFolderRepository {
    pub(super) fn remove_card(&self, project_id: Uuid, id: Uuid) {
        let mut cards = lock(&self.cards);
        let count = cards.len();
        cards.retain(|card| card.id != id || card.project_id != project_id);
        if cards.len() < count {
            lock(&self.events).retain(|event| event.card_id != id);
            lock(&self.news).retain(|row| !row.is_of_card(id));
        }
    }
}

#[async_trait]
impl CardEventRepository for MemoryFolderRepository {
    async fn add_event(&self, event: &CardEvent) -> Result<bool> {
        lock(&self.events).push(event.clone());
        Ok(true)
    }

    async fn list_events(&self, card_id: Uuid) -> Result<Vec<CardEvent>> {
        let events = lock(&self.events);
        let rows = events.iter().filter(|event| event.card_id == card_id);
        Ok(rows.cloned().collect())
    }

    async fn delete_note(&self, (card_id, id): (Uuid, Uuid), person_id: Uuid) -> Result<bool> {
        let mut events = lock(&self.events);
        let count = events.len();
        events.retain(|event| {
            let is_own = event.person_id == Some(person_id) && event.is_note();
            event.id != id || event.card_id != card_id || !is_own
        });
        Ok(events.len() < count)
    }
}
