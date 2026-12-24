use async_trait::async_trait;
use serde_json::json;

use super::hash_id::build_hash_id;
use super::SurrealStore;
use crate::domain::port::{InflightLock, Result};

const LOCK_SECS: u64 = 180;
const ACQUIRE_LOCK: &str = "LET $lock = type::record('inflight_locks', $id); \
    DELETE $lock WHERE expires_at <= time::now(); \
    RETURN IF record::exists($lock) { false } ELSE { \
        CREATE $lock SET key = $key, expires_at = time::now() + duration::from_secs($ttl); \
        true \
    };";
const RELEASE_LOCK: &str = "DELETE type::record('inflight_locks', $id)";
const FIND_LOCK: &str = "RETURN count(SELECT id FROM type::record('inflight_locks', $id) \
    WHERE expires_at > time::now())";

pub struct SurrealInflightLock {
    store: SurrealStore,
}

impl SurrealInflightLock {
    pub fn new(store: SurrealStore) -> Self {
        Self { store }
    }
}

#[async_trait]
impl InflightLock for SurrealInflightLock {
    async fn try_acquire(&self, key: &str) -> Result<bool> {
        let vars = json!({ "id": build_hash_id(key), "key": key, "ttl": LOCK_SECS });
        let answer = self.store.load_value(ACQUIRE_LOCK, vars).await?;
        Ok(answer.as_bool().unwrap_or(false))
    }

    async fn release(&self, key: &str) -> Result<()> {
        self.store
            .run(RELEASE_LOCK, json!({ "id": build_hash_id(key) }))
            .await
    }

    async fn is_held(&self, key: &str) -> Result<bool> {
        let count = self
            .store
            .load_count(FIND_LOCK, json!({ "id": build_hash_id(key) }))
            .await?;
        Ok(count > 0)
    }
}
