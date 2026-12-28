use async_trait::async_trait;
use uuid::Uuid;

use super::{lock, MemoryFolderRepository};
use crate::domain::card_event::{CardEvent, CardEventRepository};
use crate::domain::port::Result;
use crate::domain::project_card::ProjectCard;

impl MemoryFolderRepository {
    pub(super) fn remove_card(&self, project_id: Uuid, id: Uuid) {
        let mut cards = lock(&self.cards);
        let is_lost = |card: &ProjectCard| {
            card.project_id == project_id && (card.id == id || card.main_id == Some(id))
        };
        let lost: Vec<Uuid> = cards
            .iter()
            .filter(|card| is_lost(card))
            .map(|card| card.id)
            .collect();
        cards.retain(|card| !lost.contains(&card.id));
        lock(&self.events).retain(|event| !lost.contains(&event.card_id));
        lock(&self.news).retain(|row| !lost.iter().any(|id| row.is_of_card(*id)));
        lock(&self.emails).retain(|(_, row)| !lost.contains(&row.card_id) || row.sent_at.is_some());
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
