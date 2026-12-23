use async_trait::async_trait;
use serde_json::{json, Value};
use uuid::Uuid;

use super::{SurrealStore, ROW_FIELDS};
use crate::domain::marketing::{Product, Technique};
use crate::domain::marketing_port::VideoRepository;
use crate::domain::port::Result;
use crate::domain::video::{Video, VideoScript};

const STALE_CONDITION: &str = "updated_at < time::now() - 15m";
const ABANDONED_ERROR: &str =
    "The worker stopped before the render started. Create the video again.";

pub struct SurrealVideoRepository {
    store: SurrealStore,
}

impl SurrealVideoRepository {
    pub fn new(store: SurrealStore) -> Self {
        Self { store }
    }

    async fn update_video(&self, id: Uuid, changes: Value) -> Result<()> {
        let query = "UPDATE type::record('videos', <uuid>$id) MERGE $changes; \
            UPDATE type::record('videos', <uuid>$id) SET updated_at = time::now();";
        self.store
            .run(query, json!({ "id": id, "changes": changes }))
            .await
    }
}

#[async_trait]
impl VideoRepository for SurrealVideoRepository {
    async fn create(&self, product: &Product, technique: &Technique) -> Result<Video> {
        let query = format!(
            "CREATE type::record('videos', rand::uuid::v4()) SET tenant_id = $tenant_id, \
             product_id = $product_id, technique_id = $technique_id, status = 'pending', \
             scene = NULL, narration = NULL, caption = NULL, render_task_id = NULL, \
             file_name = NULL, error = NULL, created_at = time::now(), updated_at = time::now() \
             RETURN {ROW_FIELDS}"
        );
        let vars = json!({
            "tenant_id": product.tenant_id, "product_id": product.id, "technique_id": technique.id,
        });
        let created = self.store.find_row(&query, vars).await?;
        created.ok_or_else(|| anyhow::anyhow!("SurrealDB returned no video row.").into())
    }

    async fn find(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Video>> {
        let query = format!(
            "SELECT {ROW_FIELDS} FROM type::record('videos', <uuid>$id) WHERE tenant_id = $tenant_id"
        );
        self.store
            .find_row(&query, json!({ "id": id, "tenant_id": tenant_id }))
            .await
    }

    async fn list(&self, tenant_id: Uuid, limit: i64) -> Result<Vec<Video>> {
        let query = format!(
            "SELECT {ROW_FIELDS} FROM videos WHERE tenant_id = $tenant_id \
             ORDER BY created_at DESC LIMIT $limit"
        );
        self.store
            .load_rows(&query, json!({ "tenant_id": tenant_id, "limit": limit }))
            .await
    }

    async fn count_last_day(&self, tenant_id: Uuid) -> Result<i64> {
        let query = "RETURN count(SELECT id FROM videos WHERE tenant_id = $tenant_id \
            AND created_at > time::now() - 1d)";
        self.store
            .load_count(query, json!({ "tenant_id": tenant_id }))
            .await
    }

    async fn claim_next(&self) -> Result<Option<Video>> {
        let query = format!(
            "LET $next = (SELECT VALUE id FROM videos WHERE status = 'pending' \
                OR (status = 'running' AND render_task_id AND {STALE_CONDITION}) \
                ORDER BY created_at LIMIT 1)[0]; \
             IF $next THEN (UPDATE $next SET status = 'running', updated_at = time::now() \
                RETURN {ROW_FIELDS}) ELSE [] END;"
        );
        self.store.find_row(&query, Value::Null).await
    }

    async fn fail_abandoned(&self) -> Result<u64> {
        let query = format!(
            "UPDATE videos SET status = 'failed', updated_at = time::now(), error = $error \
             WHERE status = 'running' AND !render_task_id AND {STALE_CONDITION} \
             RETURN VALUE record::id(id)"
        );
        let failed: Vec<Value> = self
            .store
            .load_rows(&query, json!({ "error": ABANDONED_ERROR }))
            .await?;
        Ok(u64::try_from(failed.len()).unwrap_or(u64::MAX))
    }

    async fn save_script(&self, id: Uuid, script: &VideoScript) -> Result<()> {
        let changes = json!({
            "scene": script.scene, "narration": script.narration, "caption": script.caption,
        });
        self.update_video(id, changes).await
    }

    async fn save_render_task(&self, id: Uuid, task_id: &str) -> Result<()> {
        self.update_video(id, json!({ "render_task_id": task_id }))
            .await
    }

    async fn set_completed(&self, id: Uuid, file_name: &str) -> Result<()> {
        let changes = json!({ "status": "completed", "file_name": file_name, "error": null });
        self.update_video(id, changes).await
    }

    async fn set_failed(&self, id: Uuid, error: &str) -> Result<()> {
        self.update_video(id, json!({ "status": "failed", "error": error }))
            .await
    }
}
