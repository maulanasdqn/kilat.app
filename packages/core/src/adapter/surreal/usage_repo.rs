use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::json;
use uuid::Uuid;

use super::{SurrealStore, ROW_FIELDS};
use crate::domain::entity::UsageRecord;
use crate::domain::port::{Result, UsageRepository};

const SINCE_CONDITION: &str = "tenant_id = $tenant_id AND recorded_at >= <datetime>$since";

pub struct SurrealUsageRepository {
    store: SurrealStore,
}

impl SurrealUsageRepository {
    pub fn new(store: SurrealStore) -> Self {
        Self { store }
    }
}

#[async_trait]
impl UsageRepository for SurrealUsageRepository {
    async fn record(&self, tenant_id: Uuid, job_id: Uuid, bytes: i64) -> Result<()> {
        let query = "CREATE type::record('usage_records', rand::uuid::v4()) \
            SET tenant_id = $tenant_id, job_id = $job_id, bytes_consumed = $bytes, \
            billed = false, recorded_at = time::now()";
        let vars = json!({ "tenant_id": tenant_id, "job_id": job_id, "bytes": bytes });
        self.store.run(query, vars).await
    }

    async fn load_usage_total(&self, tenant_id: Uuid, since: DateTime<Utc>) -> Result<i64> {
        let query = format!(
            "RETURN math::sum((SELECT VALUE bytes_consumed FROM usage_records \
             WHERE {SINCE_CONDITION}))"
        );
        let vars = json!({ "tenant_id": tenant_id, "since": since });
        self.store.load_count(&query, vars).await
    }

    async fn count_for_tenant(&self, tenant_id: Uuid, since: DateTime<Utc>) -> Result<i64> {
        let query = format!("RETURN count(SELECT id FROM usage_records WHERE {SINCE_CONDITION})");
        let vars = json!({ "tenant_id": tenant_id, "since": since });
        self.store.load_count(&query, vars).await
    }

    async fn list_for_tenant(
        &self,
        tenant_id: Uuid,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<UsageRecord>> {
        let query = format!(
            "SELECT {ROW_FIELDS} FROM usage_records WHERE tenant_id = $tenant_id \
             ORDER BY recorded_at DESC LIMIT $limit START $offset"
        );
        let vars = json!({ "tenant_id": tenant_id, "limit": limit, "offset": offset });
        self.store.load_rows(&query, vars).await
    }
}
