use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::lock;
use crate::domain::billing::{BillingRepository, Subscription};
use crate::domain::port::Result;

#[derive(Default)]
pub struct MemoryBillingRepository {
    rows: Mutex<HashMap<Uuid, (Subscription, DateTime<Utc>)>>,
}

#[async_trait]
impl BillingRepository for MemoryBillingRepository {
    async fn find_subscription(&self, workspace_id: Uuid) -> Result<Option<Subscription>> {
        let rows = lock(&self.rows);
        Ok(rows.get(&workspace_id).map(|(row, _)| row.clone()))
    }

    async fn find_workspace(&self, subscription_id: &str) -> Result<Option<Uuid>> {
        let rows = lock(&self.rows);
        let found = rows
            .iter()
            .find(|(_, (row, _))| row.subscription_id == subscription_id);
        Ok(found.map(|(id, _)| *id))
    }

    async fn save_subscription(
        &self,
        workspace_id: Uuid,
        (found, read_at): (&Subscription, DateTime<Utc>),
    ) -> Result<()> {
        let mut rows = lock(&self.rows);
        let old = rows.get(&workspace_id);
        if old.is_none_or(|(_, last)| *last <= read_at) {
            rows.insert(workspace_id, (found.clone(), read_at));
        }
        Ok(())
    }
}
