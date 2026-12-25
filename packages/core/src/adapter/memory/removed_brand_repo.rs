use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::{lock, MemoryAccountRepository};
use crate::domain::own_brand::{BrandOwner, OwnBrandRepository};
use crate::domain::port::Result;
use crate::domain::removed_brand::{
    find_oldest_removal, RemovedBrand, RemovedBrandRepository, RestoreResult, RestoreRules,
};

#[async_trait]
impl RemovedBrandRepository for MemoryAccountRepository {
    async fn list_removed_brands(
        &self,
        person_id: Uuid,
        now: DateTime<Utc>,
    ) -> Result<Vec<RemovedBrand>> {
        let all = self.list_all_brands(person_id);
        let oldest = find_oldest_removal(now);
        let removed = lock(&self.removed);
        let own = all.into_iter().filter_map(|id| {
            let removed_at = *removed.get(&id)?;
            Some(RemovedBrand { id, removed_at })
        });
        Ok(own.filter(|row| row.removed_at > oldest).collect())
    }

    async fn remove_own_brand(&self, owner: BrandOwner, now: DateTime<Utc>) -> Result<bool> {
        let own = self.list_own_brands(owner.person_id).await?;
        let mut others = own.iter().filter(|id| **id != owner.workspace_id);
        let next = others.next().copied();
        let Some(next) = next.filter(|_| own.contains(&owner.workspace_id)) else {
            return Ok(false);
        };
        lock(&self.removed).insert(owner.workspace_id, now);
        for open_id in lock(&self.open_brands).values_mut() {
            if *open_id == owner.workspace_id {
                *open_id = next;
            }
        }
        Ok(true)
    }

    async fn restore_own_brand(
        &self,
        owner: BrandOwner,
        rules: RestoreRules,
    ) -> Result<RestoreResult> {
        let removed = self.list_removed_brands(owner.person_id, rules.now).await?;
        if !removed.iter().any(|row| row.id == owner.workspace_id) {
            return Ok(RestoreResult::Missing);
        }
        let count = self.list_own_brands(owner.person_id).await?.len();
        if i64::try_from(count).is_ok_and(|count| count >= rules.max) {
            return Ok(RestoreResult::Full);
        }
        lock(&self.removed).remove(&owner.workspace_id);
        Ok(RestoreResult::Restored)
    }
}
