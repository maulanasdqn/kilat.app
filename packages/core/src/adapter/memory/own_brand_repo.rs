use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::account_repo::build_tenant;
use super::{lock, MemoryAccountRepository};
use crate::domain::account::{MemberRole, SignedIn};
use crate::domain::own_brand::{BrandOwner, OwnBrandRepository};
use crate::domain::port::Result;

impl MemoryAccountRepository {
    pub fn save_post_owner(&self, post_id: Uuid, workspace_id: Uuid) {
        lock(&self.post_owners).insert(post_id, workspace_id);
    }

    pub(super) fn list_all_brands(&self, person_id: Uuid) -> Vec<Uuid> {
        let accounts = lock(&self.accounts);
        let brands = lock(&self.brands);
        let rows = accounts.iter().chain(brands.iter());
        let own = rows.filter(|row| row.person.id == person_id);
        own.map(|row| row.tenant.id).collect()
    }

    fn is_owner(&self, person_id: Uuid, workspace_id: Uuid) -> bool {
        let accounts = lock(&self.accounts);
        let brands = lock(&self.brands);
        let mut rows = accounts.iter().chain(brands.iter());
        rows.any(|row| {
            let is_own = (row.person.id, row.tenant.id) == (person_id, workspace_id);
            is_own && row.role == MemberRole::Owner
        })
    }

    pub(super) fn find_open_brand(&self, token_hash: &str, signed_in: SignedIn) -> SignedIn {
        let opened = lock(&self.open_brands);
        let Some(id) = opened.get(token_hash) else {
            return signed_in;
        };
        let brands = lock(&self.brands);
        let found = brands.iter().find(|row| {
            let is_own = row.person.id == signed_in.person.id;
            is_own && row.tenant.id == *id
        });
        match found {
            Some(brand) => SignedIn {
                person: signed_in.person,
                ..brand.clone()
            },
            None => signed_in,
        }
    }
}

#[async_trait]
impl OwnBrandRepository for MemoryAccountRepository {
    async fn list_own_brands(&self, person_id: Uuid) -> Result<Vec<Uuid>> {
        let mut own = self.list_all_brands(person_id);
        let removed = lock(&self.removed);
        own.retain(|id| !removed.contains_key(id));
        Ok(own)
    }

    async fn list_account_brands(&self, workspace_id: Uuid) -> Result<Vec<Uuid>> {
        let person_id = {
            let accounts = lock(&self.accounts);
            let brands = lock(&self.brands);
            let mut rows = accounts.iter().chain(brands.iter());
            let is_owner = |row: &&SignedIn| row.role == MemberRole::Owner;
            let found = rows.find(|row| row.tenant.id == workspace_id && is_owner(row));
            found.map(|row| row.person.id)
        };
        match person_id {
            Some(person_id) => {
                let own = self.list_own_brands(person_id).await?;
                Ok(own
                    .into_iter()
                    .filter(|id| self.is_owner(person_id, *id))
                    .collect())
            }
            None => Ok(vec![workspace_id]),
        }
    }

    async fn create_own_brand(&self, owner: BrandOwner, max: i64) -> Result<Option<Uuid>> {
        let count = self.list_own_brands(owner.person_id).await?.len();
        let accounts = lock(&self.accounts);
        let mut own = accounts.iter();
        let found = own.find(|row| row.person.id == owner.person_id);
        let found = found.filter(|row| row.role == MemberRole::Owner);
        let Some(first) = found.filter(|_| i64::try_from(count).is_ok_and(|count| count < max))
        else {
            return Ok(None);
        };
        let brand = SignedIn {
            tenant: build_tenant(&first.tenant.email),
            ..first.clone()
        };
        let id = brand.tenant.id;
        lock(&self.brands).push(brand);
        Ok(Some(id))
    }

    async fn open_own_brand(&self, token_hash: &str, workspace_id: Uuid) -> Result<bool> {
        let Some(person_id) = self.find_session_person(token_hash) else {
            return Ok(false);
        };
        let is_own = self
            .list_own_brands(person_id)
            .await?
            .contains(&workspace_id);
        if is_own {
            lock(&self.open_brands).insert(token_hash.to_string(), workspace_id);
            lock(&self.open_times).insert(person_id, Utc::now());
        }
        Ok(is_own)
    }

    async fn find_open_time(&self, person_id: Uuid) -> Result<Option<DateTime<Utc>>> {
        Ok(lock(&self.open_times).get(&person_id).copied())
    }

    async fn find_post_brand(&self, person_id: Uuid, post_id: Uuid) -> Result<Option<Uuid>> {
        let own = self.list_own_brands(person_id).await?;
        let found = lock(&self.post_owners).get(&post_id).copied();
        Ok(found.filter(|id| own.contains(id)))
    }
}
