use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::{lock, MemoryAccountRepository};
use crate::domain::account::MemberRole;
use crate::domain::left_account::{LeavingAccount, LeftAccount, LeftAccountRepository};
use crate::domain::own_brand::OwnBrandRepository;
use crate::domain::port::Result;
use crate::domain::removed_brand::find_oldest_removal;

impl MemoryAccountRepository {
    fn find_main_brand(&self, person_id: Uuid) -> Option<Uuid> {
        let rows = lock(&self.accounts);
        let mut own = rows.iter().filter(|row| row.person.id == person_id);
        let found = own.find(|row| row.role == MemberRole::Owner);
        found.map(|row| row.tenant.id)
    }

    fn find_left_at(&self, person_id: Uuid) -> Option<DateTime<Utc>> {
        let rows = lock(&self.accounts);
        let found = rows.iter().find(|row| row.person.id == person_id);
        found.and_then(|row| row.person.left_at)
    }

    fn list_left_brands(&self, (person_id, left_at): (Uuid, DateTime<Utc>)) -> Vec<Uuid> {
        let mut own = self.list_all_brands(person_id);
        let removed = lock(&self.removed);
        own.retain(|id| removed.get(id) == Some(&left_at));
        own
    }
}

#[async_trait]
impl LeftAccountRepository for MemoryAccountRepository {
    async fn load_leaving(&self, person_id: Uuid) -> Result<LeavingAccount> {
        let Some(account_id) = self.find_main_brand(person_id) else {
            return Ok(LeavingAccount::default());
        };
        Ok(LeavingAccount {
            brand_ids: self.list_own_brands(person_id).await?,
            account_ids: vec![account_id],
            other_people: 0,
        })
    }

    async fn hide_account(&self, person_id: Uuid, now: DateTime<Utc>) -> Result<bool> {
        if self.find_left_at(person_id).is_some() {
            return Ok(false);
        }
        let own = self.load_leaving(person_id).await?.brand_ids;
        lock(&self.removed).extend(own.into_iter().map(|id| (id, now)));
        self.delete_person_sessions(person_id);
        self.save_person(person_id, |person| person.left_at = Some(now))?;
        Ok(true)
    }

    async fn find_left(&self, token_hash: &str, now: DateTime<Utc>) -> Result<Option<LeftAccount>> {
        let Some(person_id) = self.find_session_person(token_hash) else {
            return Ok(None);
        };
        let left_at = self.find_left_at(person_id);
        let left_at = left_at.filter(|left_at| *left_at > find_oldest_removal(now));
        Ok(left_at.map(|left_at| LeftAccount {
            person_id,
            left_at,
            brand_ids: self.list_left_brands((person_id, left_at)),
        }))
    }

    async fn restore_account(&self, person_id: Uuid, now: DateTime<Utc>) -> Result<bool> {
        let left_at = self.find_left_at(person_id);
        let Some(left_at) = left_at.filter(|left_at| *left_at > find_oldest_removal(now)) else {
            return Ok(false);
        };
        let own = self.list_left_brands((person_id, left_at));
        lock(&self.removed).retain(|id, _| !own.contains(id));
        self.save_person(person_id, |person| person.left_at = None)?;
        Ok(true)
    }
}
