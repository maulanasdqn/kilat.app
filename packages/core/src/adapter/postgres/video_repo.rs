use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use super::map_sqlx_error;
use crate::domain::marketing::{Product, Technique};
use crate::domain::marketing_port::VideoRepository;
use crate::domain::port::Result;
use crate::domain::video::{Video, VideoScript};

const CLAIM_NEXT: &str = "UPDATE videos SET status = 'running', updated_at = NOW() WHERE id = ( \
        SELECT id FROM videos WHERE status = 'pending' \
            OR (status = 'running' AND render_task_id IS NOT NULL \
                AND updated_at < NOW() - INTERVAL '15 minutes') \
        ORDER BY created_at LIMIT 1 FOR UPDATE SKIP LOCKED) \
    RETURNING *";

const FAIL_ABANDONED: &str = "UPDATE videos SET status = 'failed', updated_at = NOW(), \
        error = 'The worker stopped before the render started. Create the video again.' \
    WHERE status = 'running' AND render_task_id IS NULL \
        AND updated_at < NOW() - INTERVAL '15 minutes'";

pub struct PgVideoRepository {
    pool: PgPool,
}

impl PgVideoRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl VideoRepository for PgVideoRepository {
    async fn create(&self, product: &Product, technique: &Technique) -> Result<Video> {
        sqlx::query_as(
            "INSERT INTO videos (tenant_id, product_id, technique_id) \
             VALUES ($1, $2, $3) RETURNING *",
        )
        .bind(product.tenant_id)
        .bind(product.id)
        .bind(technique.id)
        .fetch_one(&self.pool)
        .await
        .map_err(map_sqlx_error)
    }

    async fn find(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Video>> {
        sqlx::query_as("SELECT * FROM videos WHERE tenant_id = $1 AND id = $2")
            .bind(tenant_id)
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(map_sqlx_error)
    }

    async fn list(&self, tenant_id: Uuid, limit: i64) -> Result<Vec<Video>> {
        sqlx::query_as(
            "SELECT * FROM videos WHERE tenant_id = $1 ORDER BY created_at DESC LIMIT $2",
        )
        .bind(tenant_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_error)
    }

    async fn count_last_day(&self, tenant_id: Uuid) -> Result<i64> {
        sqlx::query_scalar(
            "SELECT COUNT(*) FROM videos \
             WHERE tenant_id = $1 AND created_at > NOW() - INTERVAL '1 day'",
        )
        .bind(tenant_id)
        .fetch_one(&self.pool)
        .await
        .map_err(map_sqlx_error)
    }

    async fn claim_next(&self) -> Result<Option<Video>> {
        sqlx::query_as(CLAIM_NEXT)
            .fetch_optional(&self.pool)
            .await
            .map_err(map_sqlx_error)
    }

    async fn fail_abandoned(&self) -> Result<u64> {
        let outcome = sqlx::query(FAIL_ABANDONED)
            .execute(&self.pool)
            .await
            .map_err(map_sqlx_error)?;
        Ok(outcome.rows_affected())
    }

    async fn save_script(&self, id: Uuid, script: &VideoScript) -> Result<()> {
        sqlx::query(
            "UPDATE videos SET scene = $2, narration = $3, caption = $4, updated_at = NOW() \
             WHERE id = $1",
        )
        .bind(id)
        .bind(&script.scene)
        .bind(&script.narration)
        .bind(&script.caption)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx_error)?;
        Ok(())
    }

    async fn save_render_task(&self, id: Uuid, task_id: &str) -> Result<()> {
        sqlx::query("UPDATE videos SET render_task_id = $2, updated_at = NOW() WHERE id = $1")
            .bind(id)
            .bind(task_id)
            .execute(&self.pool)
            .await
            .map_err(map_sqlx_error)?;
        Ok(())
    }

    async fn set_completed(&self, id: Uuid, file_name: &str) -> Result<()> {
        sqlx::query(
            "UPDATE videos SET status = 'completed', file_name = $2, error = NULL, \
             updated_at = NOW() WHERE id = $1",
        )
        .bind(id)
        .bind(file_name)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx_error)?;
        Ok(())
    }

    async fn set_failed(&self, id: Uuid, error: &str) -> Result<()> {
        sqlx::query(
            "UPDATE videos SET status = 'failed', error = $2, updated_at = NOW() WHERE id = $1",
        )
        .bind(id)
        .bind(error)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx_error)?;
        Ok(())
    }
}
