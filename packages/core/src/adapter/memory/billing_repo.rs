use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::lock;
use crate::domain::billing::{BillingRepository, BillingStatus, Subscription};
use crate::domain::plan_end::PlanEnd;
use crate::domain::port::Result;

#[derive(Default)]
pub struct MemoryBillingRepository {
    rows: Mutex<HashMap<Uuid, (Subscription, DateTime<Utc>)>>,
    customers: Mutex<HashMap<Uuid, String>>,
    ends: Mutex<Vec<PlanEnd>>,
}

#[async_trait]
impl BillingRepository for MemoryBillingRepository {
    async fn find_subscription(&self, workspace_id: Uuid) -> Result<Option<Subscription>> {
        let rows = lock(&self.rows);
        Ok(rows.get(&workspace_id).map(|(row, _)| row.clone()))
    }

    async fn list_late(&self) -> Result<Vec<Subscription>> {
        let rows = lock(&self.rows);
        let late = rows
            .iter()
            .filter(|(_, (row, _))| row.status == BillingStatus::PastDue);
        let late = late.map(|(id, (row, _))| Subscription {
            workspace_id: Some(*id),
            ..row.clone()
        });
        Ok(late.collect())
    }

    async fn find_customer(&self, workspace_id: Uuid) -> Result<Option<String>> {
        Ok(lock(&self.customers).get(&workspace_id).cloned())
    }

    async fn save_customer(&self, workspace_id: Uuid, customer_id: &str) -> Result<()> {
        let mut rows = lock(&self.customers);
        rows.entry(workspace_id)
            .or_insert_with(|| customer_id.to_string());
        Ok(())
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

    async fn save_plan_end(&self, end: &PlanEnd) -> Result<()> {
        lock(&self.ends).push(end.clone());
        Ok(())
    }

    async fn list_plan_ends(&self, workspace_id: Uuid) -> Result<Vec<PlanEnd>> {
        let rows = lock(&self.ends);
        let own = rows.iter().filter(|end| end.workspace_id == workspace_id);
        Ok(own.cloned().collect())
    }
}
