use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::json;
use uuid::Uuid;

use super::SurrealStore;
use crate::domain::billing::{BillingRepository, Subscription};
use crate::domain::plan_end::PlanEnd;
use crate::domain::port::Result;

const SAVE: &str = "RETURN {
    LET $row = type::record('subscriptions', fn::find_account($workspace_id));
    LET $old = (SELECT VALUE read_at FROM ONLY $row);
    IF $old != NONE AND $old > <datetime>$read_at { RETURN 0; };
    UPSERT $row CONTENT object::extend($found, {
        starts_at: <datetime>$found.starts_at, ends_at: <datetime>$found.ends_at,
        workspace_id: fn::find_account($workspace_id), read_at: <datetime>$read_at
    });
    RETURN 1;
}";

const SAVE_CUSTOMER: &str = "RETURN {
    LET $row = type::record('billing_customers', fn::find_account($workspace_id));
    IF record::exists($row) { RETURN 0; };
    CREATE $row SET customer_id = $customer_id;
    RETURN 1;
}";

const SAVE_END: &str = "CREATE plan_ends SET workspace_id = fn::find_account($end.workspace_id), \
    plan = $end.plan, reason = $end.reason, chosen_at = <datetime>$end.chosen_at RETURN NONE";
const LIST_ENDS: &str = "SELECT * OMIT id FROM plan_ends \
    WHERE workspace_id = fn::find_account($workspace_id) ORDER BY chosen_at";

pub struct SurrealBillingRepository {
    store: SurrealStore,
}

#[derive(serde::Deserialize)]
struct OwnerRow {
    workspace_id: Uuid,
}

#[derive(serde::Deserialize)]
struct CustomerRow {
    customer_id: String,
}

impl SurrealBillingRepository {
    pub fn new(store: SurrealStore) -> Self {
        Self { store }
    }
}

#[async_trait]
impl BillingRepository for SurrealBillingRepository {
    async fn find_subscription(&self, workspace_id: Uuid) -> Result<Option<Subscription>> {
        let query =
            "SELECT * OMIT id FROM type::record('subscriptions', fn::find_account($workspace_id))";
        let vars = json!({ "workspace_id": workspace_id });
        self.store.find_row(query, vars).await
    }

    async fn list_late(&self) -> Result<Vec<Subscription>> {
        let query = "SELECT * OMIT id FROM subscriptions WHERE status = 'past_due'";
        self.store.load_rows(query, json!({})).await
    }

    async fn find_customer(&self, workspace_id: Uuid) -> Result<Option<String>> {
        let query = "SELECT customer_id FROM type::record('billing_customers', fn::find_account($workspace_id))";
        let vars = json!({ "workspace_id": workspace_id });
        let row = self.store.find_row::<CustomerRow>(query, vars).await?;
        Ok(row.map(|row| row.customer_id))
    }

    async fn save_customer(&self, workspace_id: Uuid, customer_id: &str) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id, "customer_id": customer_id });
        self.store.load_count(SAVE_CUSTOMER, vars).await?;
        Ok(())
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

    async fn save_plan_end(&self, end: &PlanEnd) -> Result<()> {
        self.store.run(SAVE_END, json!({ "end": end })).await
    }

    async fn list_plan_ends(&self, workspace_id: Uuid) -> Result<Vec<PlanEnd>> {
        let vars = json!({ "workspace_id": workspace_id });
        self.store.load_rows(LIST_ENDS, vars).await
    }
}
