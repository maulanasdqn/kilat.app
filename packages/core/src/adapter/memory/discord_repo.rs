use std::sync::Mutex;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::lock;
use crate::domain::discord::{
    DiscordLogin, DiscordRepository, DiscordRequest, DiscordStart, OldRequests, RequestEnd,
    MOST_REQUESTS,
};
use crate::domain::port::Result;

#[derive(Clone)]
struct RequestRow {
    person_id: Uuid,
    request: DiscordRequest,
    removed_at: Option<DateTime<Utc>>,
}

#[derive(Default)]
pub struct MemoryDiscordRepository {
    starts: Mutex<Vec<DiscordStart>>,
    users: Mutex<Vec<(String, Uuid)>>,
    requests: Mutex<Vec<RequestRow>>,
}

pub struct FakeDiscord;

#[async_trait]
impl DiscordLogin for FakeDiscord {
    fn build_page(&self, key: &str) -> String {
        format!("https://discord.test/authorize?state={key}")
    }

    async fn find_user(&self, code: &str) -> Result<Option<String>> {
        Ok(code.strip_prefix("user-").map(str::to_string))
    }
}

impl MemoryDiscordRepository {
    fn update_row(&self, pair: (Uuid, Uuid), change: impl Fn(&mut RequestRow)) {
        let mut rows = lock(&self.requests);
        let found = rows
            .iter_mut()
            .find(|row| (row.person_id, row.request.id) == pair);
        if let Some(row) = found {
            change(row);
        }
    }
}

#[async_trait]
impl DiscordRepository for MemoryDiscordRepository {
    async fn save_start(&self, start: &DiscordStart) -> Result<()> {
        let mut starts = lock(&self.starts);
        starts.retain(|row| row.person_id != start.person_id);
        starts.push(start.clone());
        Ok(())
    }

    async fn take_start(&self, key: &str) -> Result<Option<DiscordStart>> {
        let mut starts = lock(&self.starts);
        let place = starts.iter().position(|row| row.key == key);
        Ok(place.map(|place| starts.remove(place)))
    }

    async fn save_user(&self, person_id: Uuid, user_id: &str) -> Result<()> {
        let mut users = lock(&self.users);
        let old = users.iter().find(|row| row.0 == user_id).map(|row| row.1);
        if let Some(old) = old.filter(|old| *old != person_id) {
            lock(&self.requests).retain(|row| row.person_id != old);
        }
        users.retain(|row| row.0 != user_id && row.1 != person_id);
        users.push((user_id.to_string(), person_id));
        Ok(())
    }

    async fn find_person(&self, user_id: &str) -> Result<Option<Uuid>> {
        let users = lock(&self.users);
        Ok(users.iter().find(|row| row.0 == user_id).map(|row| row.1))
    }

    async fn has_user(&self, person_id: Uuid) -> Result<bool> {
        Ok(lock(&self.users).iter().any(|row| row.1 == person_id))
    }

    async fn delete_user(&self, person_id: Uuid) -> Result<()> {
        lock(&self.starts).retain(|row| row.person_id != person_id);
        lock(&self.users).retain(|row| row.1 != person_id);
        lock(&self.requests).retain(|row| row.person_id != person_id);
        Ok(())
    }

    async fn save_request(&self, person_id: Uuid, request: &DiscordRequest) -> Result<RequestEnd> {
        let mut rows = lock(&self.requests);
        let is_shown = |row: &&RequestRow| row.person_id == person_id && row.removed_at.is_none();
        let mut shown = rows.iter().filter(is_shown);
        if shown.any(|row| row.request.id == request.id) {
            return Ok(RequestEnd::Known);
        }
        if rows.iter().filter(is_shown).count() >= MOST_REQUESTS {
            return Ok(RequestEnd::Full);
        }
        rows.retain(|row| row.request.id != request.id);
        rows.push(RequestRow {
            person_id,
            request: request.clone(),
            removed_at: None,
        });
        Ok(RequestEnd::Saved)
    }

    async fn list_requests(&self, person_id: Uuid) -> Result<Vec<DiscordRequest>> {
        let old = OldRequests::build(Utc::now());
        let rows = lock(&self.requests);
        let shown = rows.iter().rev().filter(|row| {
            let is_new = row.request.saved_at > old.saved_before;
            row.person_id == person_id && row.removed_at.is_none() && is_new
        });
        Ok(shown.map(|row| row.request.clone()).collect())
    }

    async fn find_request(&self, person_id: Uuid, id: Uuid) -> Result<Option<DiscordRequest>> {
        let rows = self.list_requests(person_id).await?;
        Ok(rows.into_iter().find(|row| row.id == id))
    }

    async fn set_answered(&self, person_id: Uuid, id: Uuid) -> Result<()> {
        self.update_row((person_id, id), |row| {
            row.request.answered_at.get_or_insert_with(Utc::now);
        });
        Ok(())
    }

    async fn set_removed(&self, person_id: Uuid, id: Uuid, is_removed: bool) -> Result<()> {
        let removed_at = is_removed.then(Utc::now);
        self.update_row((person_id, id), |row| row.removed_at = removed_at);
        Ok(())
    }

    async fn delete_old_requests(&self, old: OldRequests) -> Result<()> {
        lock(&self.requests).retain(|row| {
            let is_removed = row.removed_at.is_some_and(|at| at < old.removed_before);
            row.request.saved_at >= old.saved_before && !is_removed
        });
        Ok(())
    }
}
