use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::{lock, MemoryAccountRepository};
use crate::domain::brand_wait::{BrandTurn, BrandWait, BrandWaitRepository};
use crate::domain::own_brand::OwnBrandRepository;
use crate::domain::port::Result;

#[async_trait]
impl BrandWaitRepository for MemoryAccountRepository {
    async fn list_brand_turns(
        &self,
        workspace_id: Uuid,
        _since: DateTime<Utc>,
    ) -> Result<Vec<BrandTurn>> {
        let own = self.list_account_brands(workspace_id).await?;
        let waits = lock(&self.waits);
        let turns = own.into_iter().map(|id| BrandTurn {
            id,
            posts: 0,
            waits_from: waits.get(&id).copied(),
        });
        Ok(turns.collect())
    }

    async fn save_brand_waits(&self, waits: &[BrandWait], _now: DateTime<Utc>) -> Result<()> {
        let mut saved = lock(&self.waits);
        for wait in waits {
            match wait.waits_from {
                Some(from) => saved.insert(wait.id, from),
                None => saved.remove(&wait.id),
            };
        }
        Ok(())
    }

    async fn find_brand_wait(&self, workspace_id: Uuid) -> Result<Option<DateTime<Utc>>> {
        Ok(lock(&self.waits).get(&workspace_id).copied())
    }
}
