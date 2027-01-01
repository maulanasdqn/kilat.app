use async_trait::async_trait;
use serde_json::json;
use uuid::Uuid;

use super::SurrealAccountRepository;
use crate::domain::device::{Device, DeviceRepository};
use crate::domain::port::Result;

#[path = "discord_repo.rs"]
mod discord_repo;

const LIST_DEVICES: &str = "LET $person = (SELECT VALUE person_id FROM sessions \
        WHERE token_hash = $login)[0]; \
    SELECT record::id(id) AS id, device AS name, seen_at ?? created_at AS seen_at, \
        token_hash = $login AS is_this FROM sessions \
        WHERE $person AND person_id = $person AND expires_at > time::now() \
        ORDER BY is_this DESC, seen_at DESC";
const SAVE_DEVICE: &str = "LET $seen = (UPDATE sessions SET device = $name, \
        seen_at = time::now() WHERE token_hash = $login \
        AND (!seen_at OR seen_at < time::now() - 5m) RETURN VALUE person_id); \
    FOR $person IN $seen { \
        UPDATE type::record('people', <uuid>$person) SET visited_at = time::now() RETURN NONE; \
    }";
const DELETE_DEVICES: &str = "{ \
    LET $person = (SELECT VALUE person_id FROM sessions WHERE token_hash = $login)[0]; \
    LET $old = (SELECT VALUE token_hash FROM sessions WHERE $person \
        AND person_id = $person AND token_hash != $login \
        AND ($id = NULL OR record::id(id) = <uuid>$id)); \
    DELETE phones WHERE session IN $old; \
    DELETE sessions WHERE token_hash IN $old; \
    }";

impl SurrealAccountRepository {
    async fn delete_logins(&self, session: &str, id: Option<Uuid>) -> Result<()> {
        let vars = json!({ "login": session, "id": id });
        self.store.run(DELETE_DEVICES, vars).await
    }
}

#[async_trait]
impl DeviceRepository for SurrealAccountRepository {
    async fn save_device(&self, session: &str, name: &str) -> Result<()> {
        let vars = json!({ "login": session, "name": name });
        self.store.run(SAVE_DEVICE, vars).await
    }

    async fn list_devices(&self, session: &str) -> Result<Vec<Device>> {
        let vars = json!({ "login": session });
        self.store.load_rows(LIST_DEVICES, vars).await
    }

    async fn delete_device(&self, session: &str, id: Uuid) -> Result<()> {
        self.delete_logins(session, Some(id)).await
    }

    async fn delete_other_devices(&self, session: &str) -> Result<()> {
        self.delete_logins(session, None).await
    }
}
