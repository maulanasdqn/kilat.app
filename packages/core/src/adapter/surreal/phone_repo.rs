use async_trait::async_trait;
use serde_json::json;
use uuid::Uuid;

use super::retry::try_conflict_again;
use super::SurrealAccountRepository;
use crate::domain::error::DomainError;
use crate::domain::phone::{Phone, PhoneRepository};
use crate::domain::port::Result;
use crate::infrastructure::secret_token::build_token_hash;

const FIELDS: &str = "address, public_key, secret, saved_at";
const SAVE_PHONE: &str = "{ \
    LET $person = (SELECT VALUE person_id FROM sessions WHERE token_hash = $login)[0]; \
    IF !$person { RETURN NONE; }; \
    LET $open = (SELECT VALUE token_hash FROM sessions WHERE person_id = $person); \
    DELETE phones WHERE person_id = $person AND (session = $login OR session NOT IN $open); \
    UPSERT type::record('phones', $id) CONTENT object::extend($phone, { \
        session: $login, person_id: $person, saved_at: time::now() }) RETURN NONE; \
    }";
const SAVE_KEY: &str = "UPSERT sender_keys:phones SET key = key ?? $key RETURN key";

#[derive(serde::Deserialize)]
struct KeyRow {
    key: String,
}

#[async_trait]
impl PhoneRepository for SurrealAccountRepository {
    async fn save_phone(&self, session: &str, phone: &Phone) -> Result<()> {
        let id = build_token_hash(&phone.address);
        let vars = json!({ "login": session, "phone": phone, "id": id });
        let save = || self.store.run(SAVE_PHONE, vars.clone());
        try_conflict_again(save).await
    }

    async fn find_phone(&self, session: &str) -> Result<Option<Phone>> {
        let query = format!("SELECT {FIELDS} FROM phones WHERE session = $login LIMIT 1");
        let vars = json!({ "login": session });
        self.store.find_row(&query, vars).await
    }

    async fn delete_session_phone(&self, session: &str) -> Result<()> {
        let query = "DELETE phones WHERE session = $login RETURN NONE";
        self.store.run(query, json!({ "login": session })).await
    }

    async fn delete_phone(&self, address: &str) -> Result<()> {
        let query = "DELETE type::record('phones', $id) RETURN NONE";
        let vars = json!({ "id": build_token_hash(address) });
        self.store.run(query, vars).await
    }

    async fn list_phones(&self, person_id: Uuid) -> Result<Vec<Phone>> {
        let query = format!(
            "SELECT {FIELDS} FROM phones WHERE person_id = $person_id AND session IN \
                (SELECT VALUE token_hash FROM sessions WHERE person_id = $person_id \
                    AND expires_at > time::now()) ORDER BY saved_at"
        );
        let vars = json!({ "person_id": person_id });
        self.store.load_rows(&query, vars).await
    }

    async fn save_sender_key(&self, key: &str) -> Result<String> {
        let save = || {
            self.store
                .find_row::<KeyRow>(SAVE_KEY, json!({ "key": key }))
        };
        let saved = try_conflict_again(save).await?;
        let missing = || DomainError::NotFound("The key for the reminders".to_string());
        saved.map(|row| row.key).ok_or_else(missing)
    }
}
