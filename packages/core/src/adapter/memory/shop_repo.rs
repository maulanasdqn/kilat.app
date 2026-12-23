use std::sync::Mutex;

use async_trait::async_trait;
use chrono::Utc;
use uuid::Uuid;

use super::lock;
use super::shop_summary::{
    build_item_page, build_summary, is_shop_match, sort_shop_products, sort_summaries,
};
use crate::domain::list_page::ItemPage;
use crate::domain::marketing::{Product, ProductDraft};
use crate::domain::port::Result;
use crate::domain::shop::{Shop, ShopDraft, ShopSnapshot, ShopTracking};
use crate::domain::shop_list::{ShopFilter, ShopProductFilter, ShopSummary};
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
        let found = rows
            .iter()
            .position(|row| row.tenant_id == tenant_id && row.details.domain == draft.domain);
        let previous = found.map(|position| rows.remove(position));
        let shop = Shop {
            id: previous.as_ref().map_or_else(Uuid::new_v4, |row| row.id),
            tenant_id,
            details: draft.clone(),
            is_tracked: previous.is_some_and(|row| row.is_tracked),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        rows.push(shop.clone());
        Ok(shop)
    }

    async fn save_shop_product(&self, shop: &Shop, draft: &ProductDraft) -> Result<Product> {
        let product = Product {
            id: Uuid::new_v4(),
            age_days: None,
            image_key: None,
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

    async fn save_shop_tracking(&self, shop: &Shop, tracking: ShopTracking) -> Result<Shop> {
        let mut rows = lock(&self.shops);
        let found = rows.iter_mut().find(|row| row.id == shop.id);
        let saved = found.map(|row| {
            row.is_tracked = tracking.is_tracked();
            row.clone()
        });
        Ok(saved.unwrap_or_else(|| shop.clone()))
    }

    async fn list_tracked_domains(&self, tenant_id: Uuid) -> Result<Vec<String>> {
        let rows = lock(&self.shops);
        Ok(rows
            .iter()
            .filter(|row| row.tenant_id == tenant_id && row.is_tracked)
            .map(|row| row.details.domain.clone())
            .collect())
    }

    async fn list_shops(
        &self,
        tenant_id: Uuid,
        filter: &ShopFilter,
    ) -> Result<ItemPage<ShopSummary>> {
        let shops = lock(&self.shops);
        let products = lock(&self.products);
        let mut summaries: Vec<ShopSummary> = shops
            .iter()
            .filter(|shop| shop.tenant_id == tenant_id && is_shop_match(shop, filter))
            .map(|shop| build_summary(shop, &products))
            .collect();
        sort_summaries(&mut summaries, filter.sort);
        Ok(build_item_page(&summaries, &filter.list))
    }

    async fn find_shop_summary(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<ShopSummary>> {
        let shop = self.find_shop(tenant_id, id).await?;
        let products = lock(&self.products);
        Ok(shop.map(|row| build_summary(&row, &products)))
    }

    async fn list_shop_snapshots(&self, tenant_id: Uuid, id: Uuid) -> Result<Vec<ShopSnapshot>> {
        let shop = self.find_shop(tenant_id, id).await?;
        Ok(shop
            .map(|row| ShopSnapshot {
                product_count: row.details.product_count,
                captured_at: row.updated_at,
            })
            .into_iter()
            .collect())
    }

    async fn list_shop_products(
        &self,
        shop: &Shop,
        filter: &ShopProductFilter,
    ) -> Result<ItemPage<Product>> {
        let products = lock(&self.products);
        let mut owned: Vec<&Product> = products
            .iter()
            .filter(|row| row.shop_id == Some(shop.id))
            .filter(|row| filter.list.is_text_match(&[Some(&row.details.title)]))
            .collect();
        sort_shop_products(&mut owned, filter.sort);
        let rows: Vec<Product> = owned.into_iter().cloned().collect();
        Ok(build_item_page(&rows, &filter.list))
    }
}
