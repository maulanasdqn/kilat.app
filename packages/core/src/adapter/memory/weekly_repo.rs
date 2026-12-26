use async_trait::async_trait;
use chrono::NaiveDate;
use uuid::Uuid;

use super::{lock, MemoryPostRepository};
use crate::domain::port::Result;
use crate::domain::weekly_posts::{build_next_turn, WeeklyEnd, WeeklyPosts, WeeklyRepository};

impl MemoryPostRepository {
    fn update_weekly(&self, workspace_id: Uuid, update: impl FnOnce(&mut WeeklyPosts)) {
        let mut weekly = lock(&self.weekly);
        let mut rows = weekly.iter_mut();
        if let Some(row) = rows.find(|row| row.workspace_id == workspace_id) {
            update(row);
        }
    }
}

#[async_trait]
impl WeeklyRepository for MemoryPostRepository {
    async fn find_weekly(&self, workspace_id: Uuid) -> Result<Option<WeeklyPosts>> {
        let weekly = lock(&self.weekly);
        let mut rows = weekly.iter();
        Ok(rows.find(|row| row.workspace_id == workspace_id).cloned())
    }

    async fn save_weekly(&self, new: &WeeklyPosts) -> Result<()> {
        let mut weekly = lock(&self.weekly);
        weekly.retain(|row| row.workspace_id != new.workspace_id);
        weekly.push(new.clone());
        Ok(())
    }

    async fn stop_weekly(&self, workspace_id: Uuid) -> Result<()> {
        self.update_weekly(workspace_id, |row| row.is_on = false);
        Ok(())
    }

    async fn list_weekly(&self) -> Result<Vec<WeeklyPosts>> {
        let weekly = lock(&self.weekly);
        Ok(weekly.iter().filter(|row| row.is_on).cloned().collect())
    }

    async fn take_monday(&self, workspace_id: Uuid, monday: NaiveDate) -> Result<bool> {
        let mut is_taken = false;
        self.update_weekly(workspace_id, |row| {
            is_taken = row.is_on && row.next_monday <= monday;
            if is_taken {
                row.next_monday = build_next_turn(monday);
            }
        });
        Ok(is_taken)
    }

    async fn restore_monday(&self, workspace_id: Uuid, monday: NaiveDate) -> Result<()> {
        self.update_weekly(workspace_id, |row| row.next_monday = monday);
        Ok(())
    }

    async fn save_weekly_end(&self, workspace_id: Uuid, end: WeeklyEnd) -> Result<()> {
        self.update_weekly(workspace_id, |row| row.last = Some(end));
        Ok(())
    }
}
