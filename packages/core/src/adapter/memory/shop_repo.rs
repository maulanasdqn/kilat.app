use std::collections::HashSet;
use std::sync::Mutex;

use async_trait::async_trait;
use chrono::Utc;
use uuid::Uuid;

use super::lock;
use super::shop_summary::{
    build_item_page, build_summary, is_shop_match, sort_shop_products, sort_summaries,
};
use crate::domain::brand_index::format_name_key;
use crate::domain::list_page::{ItemPage, ListFilter};
use crate::domain::marketing::{Product, ProductDraft};
use crate::domain::niche::build_top_niches;
use crate::domain::port::Result;
use crate::domain::shop::{
    list_domain_forms, Shop, ShopDraft, ShopReader, ShopSnapshot, ShopTracking,
};
use crate::domain::shop_list::{ShopFilter, ShopProductFilter, ShopSummary};
use crate::domain::shop_port::ShopRepository;

#[derive(Default)]
pub struct MemoryShopRepository {
    shops: Mutex<Vec<Shop>>,
    pub(super) products: Mutex<Vec<Product>>,
    follows: Mutex<HashSet<(Uuid, Uuid)>>,
}

impl MemoryShopRepository {
    fn build_reader_shop(&self, shop: &Shop, workspace_id: Uuid) -> Shop {
        Shop {
            is_tracked: lock(&self.follows).contains(&(workspace_id, shop.id)),
            ..shop.clone()
        }
    }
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
            is_tracked: false,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        rows.push(shop.clone());
        Ok(shop)
    }

    async fn save_shop_product(&self, shop: &Shop, draft: &ProductDraft) -> Result<Product> {
        let mut rows = lock(&self.products);
        let is_same = |row: &Product| {
            row.shop_id == Some(shop.id) && row.details.source_url == draft.source_url
        };
        let found = rows.iter().position(is_same);
        let old = found.map(|place| rows.remove(place));
        let product = Product {
            id: old.as_ref().map_or_else(Uuid::new_v4, |row| row.id),
            colors: old.map(|row| row.colors).unwrap_or_default(),
            age_days: None,
            image_key: None,
            place_move: None,
            was_price: None,
            back: None,
            tenant_id: shop.tenant_id,
            shop_id: Some(shop.id),
            details: draft.clone(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        rows.push(product.clone());
        Ok(product)
    }

    async fn find_shop(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Shop>> {
        let rows = lock(&self.shops);
        let shop = rows
            .iter()
            .find(|row| row.tenant_id == tenant_id && row.id == id);
        Ok(shop.cloned())
    }

    async fn find_shop_domain(&self, tenant_id: Uuid, domain: &str) -> Result<Option<Shop>> {
        let rows = lock(&self.shops);
        let forms = list_domain_forms(domain);
        let mut owned = rows.iter().filter(|row| row.tenant_id == tenant_id);
        let shop = owned.find(|row| forms.contains(&row.details.domain));
        Ok(shop.cloned())
    }

    async fn save_shop_tracking(
        &self,
        shop: &Shop,
        workspace_id: Uuid,
        tracking: ShopTracking,
    ) -> Result<Shop> {
        let follow = (workspace_id, shop.id);
        match tracking {
            ShopTracking::Tracked => lock(&self.follows).insert(follow),
            ShopTracking::Untracked => lock(&self.follows).remove(&follow),
        };
        Ok(self.build_reader_shop(shop, workspace_id))
    }

    async fn list_niches(&self, tenant_id: Uuid, limit: usize) -> Result<Vec<String>> {
        let shops = lock(&self.shops);
        let owned = shops.iter().filter(|row| row.tenant_id == tenant_id);
        let niches = owned.map(|row| row.details.niches.clone()).collect();
        Ok(build_top_niches(niches, limit))
    }

    async fn list_niche_shops(&self, tenant_id: Uuid, list: &ListFilter) -> Result<Vec<Uuid>> {
        let shops = lock(&self.shops);
        let owned = shops.iter().filter(|row| row.tenant_id == tenant_id);
        let found = owned.filter(|row| list.is_niche_match(&row.details.niches));
        Ok(found.map(|row| row.id).collect())
    }

    async fn list_niche_domains(&self, tenant_id: Uuid, niche: &str) -> Result<Vec<String>> {
        Ok(lock(&self.shops)
            .iter()
            .filter(|row| row.tenant_id == tenant_id)
            .filter(|row| row.details.niches.iter().any(|name| name == niche))
            .map(|row| row.details.domain.replace("www.", ""))
            .collect())
    }

    async fn list_tracked_ids(&self, workspace_id: Uuid) -> Result<Vec<Uuid>> {
        let follows = lock(&self.follows);
        let mine = follows.iter().filter(|row| row.0 == workspace_id);
        Ok(mine.map(|row| row.1).collect())
    }

    async fn list_named_shops(&self, tenant_id: Uuid, names: &[String]) -> Result<Vec<Shop>> {
        let names: HashSet<String> = names.iter().map(|name| format_name_key(name)).collect();
        let shops = lock(&self.shops);
        let owned = shops.iter().filter(|row| row.tenant_id == tenant_id);
        let found = owned.filter(|row| names.contains(&format_name_key(&row.details.name)));
        Ok(found.cloned().collect())
    }

    async fn list_tracked_domains(&self, tenant_id: Uuid) -> Result<Vec<String>> {
        let followed: HashSet<Uuid> = lock(&self.follows).iter().map(|row| row.1).collect();
        Ok(lock(&self.shops)
            .iter()
            .filter(|row| row.tenant_id == tenant_id && followed.contains(&row.id))
            .map(|row| row.details.domain.clone())
            .collect())
    }

    async fn list_shops(
        &self,
        reader: ShopReader,
        filter: &ShopFilter,
    ) -> Result<ItemPage<ShopSummary>> {
        let shops = lock(&self.shops);
        let products = lock(&self.products);
        let mut summaries: Vec<ShopSummary> = shops
            .iter()
            .filter(|shop| shop.tenant_id == reader.catalog_id)
            .map(|shop| self.build_reader_shop(shop, reader.workspace_id))
            .filter(|shop| is_shop_match(shop, filter))
            .map(|shop| build_summary(&shop, &products))
            .collect();
        sort_summaries(&mut summaries, filter.sort);
        Ok(build_item_page(&summaries, &filter.list))
    }

    async fn find_shop_summary(&self, reader: ShopReader, id: Uuid) -> Result<Option<ShopSummary>> {
        let shop = self.find_shop(reader.catalog_id, id).await?;
        let products = lock(&self.products);
        Ok(shop
            .map(|row| self.build_reader_shop(&row, reader.workspace_id))
            .map(|row| build_summary(&row, &products)))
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
            .filter(|row| filter.has_all_colors || !row.colors.is_extra_color)
            .collect();
        sort_shop_products(&mut owned, filter.sort);
        let rows: Vec<Product> = owned.into_iter().cloned().collect();
        Ok(build_item_page(&rows, &filter.list))
    }
}
