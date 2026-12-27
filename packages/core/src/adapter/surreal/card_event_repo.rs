use async_trait::async_trait;
use serde_json::json;
use uuid::Uuid;

use super::SurrealFolderRepository;
use crate::adapter::surreal::ROW_FIELDS;
use crate::domain::card_event::{CardEvent, CardEventRepository, MOST_EVENTS};
use crate::domain::port::Result;

const ADD_EVENT: &str = "RETURN {
    LET $count = (SELECT count() FROM card_events WHERE card_id = $event.card_id GROUP ALL)[0];
    IF ($count.count ?? 0) >= $max { RETURN 0; };
    CREATE type::record('card_events', <uuid>$event.id) CONTENT object::extend(
        object::remove($event, 'id'), { created_at: <datetime>$event.created_at }) RETURN NONE;
    RETURN 1;
}";
const DELETE_NOTE: &str = "RETURN array::len((DELETE type::record('card_events', <uuid>$id) \
    WHERE card_id = $card_id AND kind = 'note' AND person_id = $person_id RETURN BEFORE))";

#[async_trait]
impl CardEventRepository for SurrealFolderRepository {
    async fn add_event(&self, event: &CardEvent) -> Result<bool> {
        let vars = json!({ "event": event, "max": MOST_EVENTS });
        self.run_turn(ADD_EVENT, vars).await
    }

    async fn list_events(&self, card_id: Uuid) -> Result<Vec<CardEvent>> {
        let query = format!(
            "SELECT {ROW_FIELDS} FROM card_events WHERE card_id = $card_id ORDER BY created_at"
        );
        let vars = json!({ "card_id": card_id });
        self.store.load_rows(&query, vars).await
    }

    async fn delete_note(&self, (card_id, id): (Uuid, Uuid), person_id: Uuid) -> Result<bool> {
        let vars = json!({ "card_id": card_id, "id": id, "person_id": person_id });
        self.run_turn(DELETE_NOTE, vars).await
    }
}
