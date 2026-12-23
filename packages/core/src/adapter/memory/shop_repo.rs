use std::sync::Mutex;

use async_trait::async_trait;
use chrono::Utc;
use uuid::Uuid;

use super::lock;
use crate::domain::marketing::{Product, ProductDraft};
use crate::domain::port::Result;
use crate::domain::shop::{Shop, ShopDraft};
use crate::domain::shop_port::ShopRepository;

#[derive(Default)]
pub struct MemoryShopRepository {
    shops: Mutex<Vec<Shop>>,
    products: Mutex<Vec<Product>>,
}

#[async_trait]
impl ShopRepository for MemoryShopRepository {
    async fn save_shop(&self, tenant_id: Uuid, draft: &ShopDraft) -> Result<Shop> {
        let mut rows = lock(&self.shops);
        rows.retain(|row| !(row.tenant_id == tenant_id && row.details.domain == draft.domain));
        let shop = Shop {
            id: Uuid::new_v4(),
            tenant_id,
            details: draft.clone(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        rows.push(shop.clone());
        Ok(shop)
    }

    async fn save_shop_product(&self, shop: &Shop, draft: &ProductDraft) -> Result<Product> {
        let product = Product {
            id: Uuid::new_v4(),
            tenant_id: shop.tenant_id,
            shop_id: Some(shop.id),
            details: draft.clone(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        lock(&self.products).push(product.clone());
        Ok(product)
    }

    async fn find_shop(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Shop>> {
        let rows = lock(&self.shops);
        let shop = rows
            .iter()
            .find(|row| row.tenant_id == tenant_id && row.id == id);
        Ok(shop.cloned())
    }
}
