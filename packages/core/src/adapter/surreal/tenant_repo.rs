use async_trait::async_trait;
use serde_json::json;
use uuid::Uuid;

use super::{validate_found, SurrealStore, ROW_FIELDS};
use crate::domain::entity::{Tenant, TenantPlan};
use crate::domain::port::{Result, TenantRepository};

const UPDATE_TENANT: &str = "UPDATE type::record('tenants', <uuid>$id) MERGE $changes \
    RETURN VALUE record::id(id)";

const UPDATE_BRANDS: &str = "UPDATE tenants SET active = $active \
    WHERE account_id = <string>$id RETURN NONE";

pub struct SurrealTenantRepository {
    store: SurrealStore,
}

impl SurrealTenantRepository {
    pub fn new(store: SurrealStore) -> Self {
        Self { store }
    }

    async fn update_tenant(&self, id: Uuid, changes: serde_json::Value) -> Result<()> {
        let updated: Vec<String> = self
            .store
            .load_rows(UPDATE_TENANT, json!({ "id": id, "changes": changes }))
            .await?;
        validate_found(updated.len(), "tenant", id)
    }
}

pub(super) fn build_api_key() -> String {
    format!("sk_{}", Uuid::new_v4())
}

#[async_trait]
impl TenantRepository for SurrealTenantRepository {
    async fn find_by_api_key(&self, key: &str) -> Result<Option<Tenant>> {
        let query = format!(
            "SELECT {ROW_FIELDS} FROM tenants WHERE api_key = $key AND !removed_at LIMIT 1"
        );
        self.store.find_row(&query, json!({ "key": key })).await
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Tenant>> {
        let query = format!("SELECT {ROW_FIELDS} FROM type::record('tenants', <uuid>$id)");
        self.store.find_row(&query, json!({ "id": id })).await
    }

    async fn create(&self, email: &str, plan: TenantPlan) -> Result<Tenant> {
        let query = format!(
            "CREATE type::record('tenants', rand::uuid::v4()) SET email = $email, \
             api_key = $api_key, plan = $plan, active = true, rate_limit_rpm = 10, \
             concurrent_limit = 2, webhook_url = NULL, created_at = time::now() \
             RETURN {ROW_FIELDS}"
        );
        let vars = json!({ "email": email, "api_key": build_api_key(), "plan": plan });
        let created = self.store.find_row(&query, vars).await?;
        created.ok_or_else(|| anyhow::anyhow!("SurrealDB returned no tenant row.").into())
    }

    async fn list(&self, limit: i64, offset: i64) -> Result<Vec<Tenant>> {
        let query = format!(
            "SELECT {ROW_FIELDS} FROM tenants ORDER BY created_at DESC \
             LIMIT $limit START $offset"
        );
        let vars = json!({ "limit": limit, "offset": offset });
        self.store.load_rows(&query, vars).await
    }

    async fn update_plan(&self, id: Uuid, plan: TenantPlan) -> Result<()> {
        self.update_tenant(id, json!({ "plan": plan })).await
    }

    async fn set_active(&self, id: Uuid, active: bool) -> Result<()> {
        let vars = json!({ "id": id, "active": active });
        self.store.run(UPDATE_BRANDS, vars).await?;
        self.update_tenant(id, json!({ "active": active })).await
    }

    async fn set_webhook_url(&self, id: Uuid, url: Option<&str>) -> Result<()> {
        self.update_tenant(id, json!({ "webhook_url": url })).await
    }

    async fn set_limits(&self, id: Uuid, rate_limit_rpm: i32, concurrent_limit: i32) -> Result<()> {
        let changes = json!({
            "rate_limit_rpm": rate_limit_rpm,
            "concurrent_limit": concurrent_limit,
        });
        self.update_tenant(id, changes).await
    }

    async fn regenerate_api_key(&self, id: Uuid) -> Result<String> {
        let new_key = build_api_key();
        self.update_tenant(id, json!({ "api_key": new_key }))
            .await?;
        Ok(new_key)
    }
}
