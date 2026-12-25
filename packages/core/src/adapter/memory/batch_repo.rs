use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::{lock, MemoryPostRepository};
use crate::domain::port::Result;
use crate::domain::post_batch::{BatchRepository, BatchRow, PostBatch};

impl MemoryPostRepository {
    fn update_batch(&self, workspace_id: Uuid, update: impl FnOnce(&mut PostBatch)) {
        let mut batches = lock(&self.batches);
        let mut rows = batches.iter_mut();
        if let Some(batch) = rows.find(|batch| batch.workspace_id == workspace_id) {
            update(batch);
        }
    }
}

#[async_trait]
impl BatchRepository for MemoryPostRepository {
    async fn start_batch(&self, batch: &PostBatch) -> Result<bool> {
        let mut batches = lock(&self.batches);
        let is_same = |old: &PostBatch| old.workspace_id == batch.workspace_id;
        let mut same = batches.iter().filter(|old| is_same(old));
        if same.any(|old| old.is_running(batch.moved_at)) {
            return Ok(false);
        }
        batches.retain(|old| !is_same(old));
        batches.push(batch.clone());
        Ok(true)
    }

    async fn open_batch(&self, workspace_id: Uuid, now: DateTime<Utc>) -> Result<bool> {
        let mut is_opened = false;
        self.update_batch(workspace_id, |batch| {
            is_opened = !batch.is_running(now);
            if is_opened {
                batch.is_open = true;
                batch.moved_at = now;
            }
        });
        Ok(is_opened)
    }

    async fn close_batch(&self, workspace_id: Uuid) -> Result<()> {
        self.update_batch(workspace_id, |batch| batch.is_open = false);
        Ok(())
    }

    async fn find_batch(&self, workspace_id: Uuid) -> Result<Option<PostBatch>> {
        let batches = lock(&self.batches);
        let mut rows = batches.iter();
        Ok(rows.find(|row| row.workspace_id == workspace_id).cloned())
    }

    async fn save_batch_row(
        &self,
        workspace_id: Uuid,
        (place, row): (usize, &BatchRow),
    ) -> Result<()> {
        self.update_batch(workspace_id, |batch| {
            batch.moved_at = Utc::now();
            if let Some(old) = batch.rows.get_mut(place) {
                *old = row.clone();
            }
        });
        Ok(())
    }

    async fn save_batch_seen(&self, workspace_id: Uuid, now: DateTime<Utc>) -> Result<()> {
        self.update_batch(workspace_id, |batch| batch.seen_at = Some(now));
        Ok(())
    }

    async fn list_hidden_ideas(&self, workspace_id: Uuid) -> Result<Vec<String>> {
        let rows = lock(&self.hidden);
        let own = rows.iter().filter(|(owner, _)| *owner == workspace_id);
        Ok(own.map(|(_, key)| key.clone()).collect())
    }

    async fn hide_idea(&self, workspace_id: Uuid, key: &str) -> Result<()> {
        lock(&self.hidden).push((workspace_id, key.to_string()));
        Ok(())
    }

    async fn restore_idea(&self, workspace_id: Uuid, key: &str) -> Result<()> {
        lock(&self.hidden).retain(|(owner, old)| *owner != workspace_id || old != key);
        Ok(())
    }
}
