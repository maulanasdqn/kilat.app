use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::json;
use uuid::Uuid;

use super::SurrealStore;
use crate::domain::billing::{BillingRepository, Subscription};
use crate::domain::port::Result;

const SAVE: &str = "RETURN {
    LET $row = type::record('subscriptions', $workspace_id);
    LET $old = (SELECT VALUE read_at FROM ONLY $row);
    IF $old != NONE AND $old > <datetime>$read_at { RETURN 0; };
    UPSERT $row CONTENT object::extend($found, {
        starts_at: <datetime>$found.starts_at, ends_at: <datetime>$found.ends_at,
        workspace_id: $workspace_id, read_at: <datetime>$read_at
    });
    RETURN 1;
}";

pub struct SurrealBillingRepository {
    store: SurrealStore,
}

#[derive(serde::Deserialize)]
struct OwnerRow {
    workspace_id: Uuid,
}

impl SurrealBillingRepository {
    pub fn new(store: SurrealStore) -> Self {
        Self { store }
    }
}

#[async_trait]
impl BillingRepository for SurrealBillingRepository {
    async fn find_subscription(&self, workspace_id: Uuid) -> Result<Option<Subscription>> {
        let query = "SELECT * OMIT id FROM type::record('subscriptions', $workspace_id)";
        let vars = json!({ "workspace_id": workspace_id });
        self.store.find_row(query, vars).await
    }

    async fn find_workspace(&self, subscription_id: &str) -> Result<Option<Uuid>> {
        let query = "SELECT workspace_id FROM subscriptions WHERE subscription_id = $id LIMIT 1";
        let vars = json!({ "id": subscription_id });
        let row = self.store.find_row::<OwnerRow>(query, vars).await?;
        Ok(row.map(|row| row.workspace_id))
    }

    async fn save_subscription(
        &self,
        workspace_id: Uuid,
        (found, read_at): (&Subscription, DateTime<Utc>),
    ) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id, "found": found, "read_at": read_at });
        self.store.load_count(SAVE, vars).await?;
        Ok(())
    }
}
