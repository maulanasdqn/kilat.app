use std::sync::Mutex;

use async_trait::async_trait;
use chrono::Utc;
use uuid::Uuid;

use super::lock;
use crate::domain::marketing::{
    Ad, AdDraft, Product, ProductDraft, ProductSnapshot, Technique, TechniqueDraft,
};
use crate::domain::marketing_port::MarketingRepository;
use crate::domain::port::Result;

#[derive(Default)]
pub struct MemoryMarketingRepository {
    products: Mutex<Vec<Product>>,
    ads: Mutex<Vec<Ad>>,
    techniques: Mutex<Vec<Technique>>,
}

fn to_limit(limit: i64) -> usize {
    usize::try_from(limit).unwrap_or(0)
}

#[async_trait]
impl MarketingRepository for MemoryMarketingRepository {
    async fn save_product(&self, tenant_id: Uuid, draft: &ProductDraft) -> Result<Product> {
        let product = Product {
            id: Uuid::new_v4(),
            tenant_id,
            details: draft.clone(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        lock(&self.products).push(product.clone());
        Ok(product)
    }

    async fn find_product(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Product>> {
        let rows = lock(&self.products);
        let product = rows
            .iter()
            .find(|row| row.tenant_id == tenant_id && row.id == id);
        Ok(product.cloned())
    }

    async fn list_products(&self, tenant_id: Uuid, limit: i64) -> Result<Vec<Product>> {
        let rows = lock(&self.products);
        let owned = rows.iter().filter(|row| row.tenant_id == tenant_id);
        Ok(owned.take(to_limit(limit)).cloned().collect())
    }

    async fn list_snapshots(&self, tenant_id: Uuid, id: Uuid) -> Result<Vec<ProductSnapshot>> {
        let product = self.find_product(tenant_id, id).await?;
        let snapshot = product.map(|row| ProductSnapshot {
            price: row.details.price,
            sold_count: row.details.sold_count,
            captured_at: row.updated_at,
        });
        Ok(snapshot.into_iter().collect())
    }

    async fn save_ad(&self, tenant_id: Uuid, draft: &AdDraft) -> Result<Ad> {
        let ad = Ad {
            id: Uuid::new_v4(),
            tenant_id,
            details: draft.clone(),
            created_at: Utc::now(),
        };
        lock(&self.ads).push(ad.clone());
        Ok(ad)
    }

    async fn find_ad(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Ad>> {
        let rows = lock(&self.ads);
        let ad = rows
            .iter()
            .find(|row| row.tenant_id == tenant_id && row.id == id);
        Ok(ad.cloned())
    }

    async fn list_ads(&self, tenant_id: Uuid, limit: i64) -> Result<Vec<Ad>> {
        let rows = lock(&self.ads);
        let owned = rows.iter().filter(|row| row.tenant_id == tenant_id);
        Ok(owned.take(to_limit(limit)).cloned().collect())
    }

    async fn create_technique(&self, ad: &Ad, draft: &TechniqueDraft) -> Result<Technique> {
        let technique = Technique {
            id: Uuid::new_v4(),
            tenant_id: ad.tenant_id,
            ad_id: ad.id,
            details: draft.clone(),
            created_at: Utc::now(),
        };
        lock(&self.techniques).push(technique.clone());
        Ok(technique)
    }

    async fn find_technique(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Technique>> {
        let rows = lock(&self.techniques);
        let technique = rows
            .iter()
            .find(|row| row.tenant_id == tenant_id && row.id == id);
        Ok(technique.cloned())
    }

    async fn list_techniques(&self, tenant_id: Uuid, limit: i64) -> Result<Vec<Technique>> {
        let rows = lock(&self.techniques);
        let owned = rows.iter().filter(|row| row.tenant_id == tenant_id);
        Ok(owned.take(to_limit(limit)).cloned().collect())
    }
}
