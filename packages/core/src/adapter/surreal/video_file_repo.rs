use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::{json, Value};
use uuid::Uuid;

use super::SurrealSceneRepository;
use crate::domain::port::Result;
use crate::domain::scene_port::VideoFileRepository;
use crate::domain::video_file::{find_late_start, FileEnd, OwnedFile, VideoFile};

const FIELDS: &str = "workspace_id, post_id, file";
const OPEN: &str = "file.state IN ['waiting', 'running']";

fn build_claim() -> String {
    format!(
        "RETURN {{ \
        LET $rows = (SELECT id, file.asked_at AS asked_at FROM post_videos \
            WHERE file.state = 'waiting' OR (file.state = 'running' \
            AND <datetime>file.started_at < <datetime>$late) ORDER BY asked_at LIMIT 1); \
        IF array::len($rows) = 0 {{ RETURN []; }}; \
        RETURN (UPDATE $rows[0].id SET file.state = 'running', file.started_at = $now, \
            file.tries = (file.tries ?? 0) + 1 RETURN {FIELDS}); }}"
    )
}

impl SurrealSceneRepository {
    async fn has_update(&self, query: &str, vars: Value) -> Result<bool> {
        let query = format!("RETURN array::len(({query}))");
        Ok(self.store.load_count(&query, vars).await? > 0)
    }
}

#[async_trait]
impl VideoFileRepository for SurrealSceneRepository {
    async fn start_file(
        &self,
        (workspace_id, post_id): (Uuid, Uuid),
        file: &VideoFile,
    ) -> Result<bool> {
        let query = format!(
            "UPDATE type::record('post_videos', <uuid>$post_id) SET file = $file, is_told = false \
            WHERE workspace_id = $workspace_id AND !({OPEN}) RETURN post_id"
        );
        let vars = json!({ "workspace_id": workspace_id, "post_id": post_id, "file": file });
        self.has_update(&query, vars).await
    }

    async fn claim_file(&self, now: DateTime<Utc>) -> Result<Option<OwnedFile>> {
        let vars = json!({ "now": now, "late": find_late_start(now) });
        self.store.find_row(&build_claim(), vars).await
    }

    async fn save_file_end(&self, post_id: Uuid, end: &FileEnd) -> Result<bool> {
        let query = "UPDATE type::record('post_videos', <uuid>$post_id) SET \
            file.state = $end.state, file.key = $end.key, file.problem = $end.problem, \
            file.ended_at = $end.ended_at \
            WHERE file.id = $end.id AND file.state = 'running' RETURN post_id";
        let vars = json!({ "post_id": post_id, "end": end });
        self.has_update(query, vars).await
    }

    async fn load_usual_seconds(&self) -> Result<Option<i64>> {
        let query = "RETURN (SELECT VALUE duration::secs(<datetime>file.ended_at - \
            <datetime>file.started_at) FROM post_videos WHERE file.state = 'ready' \
            ORDER BY file.ended_at DESC LIMIT 10)";
        let seconds: Vec<i64> = self.store.load_rows(query, Value::Null).await?;
        let count = i64::try_from(seconds.len()).unwrap_or(1);
        Ok((!seconds.is_empty()).then(|| seconds.iter().sum::<i64>() / count + 1))
    }

    async fn count_before(&self, asked_at: DateTime<Utc>) -> Result<i64> {
        let query = format!(
            "RETURN count(SELECT id FROM post_videos WHERE {OPEN} \
            AND <datetime>file.asked_at < <datetime>$asked_at)"
        );
        let vars = json!({ "asked_at": asked_at });
        self.store.load_count(&query, vars).await
    }

    async fn list_news(&self, workspace_id: Uuid) -> Result<Vec<OwnedFile>> {
        let query = format!(
            "SELECT {FIELDS} FROM post_videos WHERE workspace_id = $workspace_id \
            AND file.is_seen = false LIMIT 20"
        );
        let vars = json!({ "workspace_id": workspace_id });
        self.store.load_rows(&query, vars).await
    }

    async fn save_seen(&self, workspace_id: Uuid, post_id: Uuid) -> Result<()> {
        let query = "UPDATE type::record('post_videos', <uuid>$post_id) SET file.is_seen = true \
            WHERE workspace_id = $workspace_id AND file.state IN ['ready', 'failed'] RETURN NONE";
        let vars = json!({ "workspace_id": workspace_id, "post_id": post_id });
        self.store.run(query, vars).await
    }

    async fn take_untold(&self, before: DateTime<Utc>) -> Result<Vec<OwnedFile>> {
        let query = format!(
            "UPDATE post_videos SET is_told = true WHERE file.state IN ['ready', 'failed'] \
            AND is_told = false AND <datetime>file.ended_at < <datetime>$before RETURN {FIELDS}"
        );
        let vars = json!({ "before": before });
        self.store.load_rows(&query, vars).await
    }
}
