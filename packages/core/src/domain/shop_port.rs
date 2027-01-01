use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::list_page::{ItemPage, ListFilter};
use super::marketing::{Product, ProductDraft};
use super::port::Result;
use super::shop::{Shop, ShopDraft, ShopReader, ShopSnapshot, ShopTracking};
use super::shop_figures::ShopFigures;
use super::shop_list::{ShopFilter, ShopProductFilter, ShopSummary};
use super::tiktok_profile::{TikTokFigures, TikTokProfile};
use super::week_change::PriceDrop;

#[async_trait]
pub trait ProductStockRepository: Send + Sync {
    async fn save_sold_out(&self, (tenant_id, id): (Uuid, Uuid), is_sold_out: bool) -> Result<()>;
}

#[async_trait]
pub trait ProductColorRepository: Send + Sync {
    async fn save_colors(&self, shop: &Shop) -> Result<()>;
    async fn list_other_colors(&self, product: &Product) -> Result<Vec<Product>>;
}

#[async_trait]
pub trait ShopRepository: ProductStockRepository + ProductColorRepository {
    async fn save_shop(&self, tenant_id: Uuid, draft: &ShopDraft) -> Result<Shop>;
    async fn save_shop_product(&self, shop: &Shop, draft: &ProductDraft) -> Result<Product>;
    async fn find_shop(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Shop>>;
    async fn find_shop_domain(&self, tenant_id: Uuid, domain: &str) -> Result<Option<Shop>>;
    async fn save_shop_tracking(
        &self,
        shop: &Shop,
        workspace_id: Uuid,
        tracking: ShopTracking,
    ) -> Result<Shop>;
    async fn list_niches(&self, tenant_id: Uuid, limit: usize) -> Result<Vec<String>>;
    async fn list_niche_shops(&self, tenant_id: Uuid, list: &ListFilter) -> Result<Vec<Uuid>>;
    async fn list_niche_domains(&self, tenant_id: Uuid, niche: &str) -> Result<Vec<String>>;
    async fn list_tracked_ids(&self, workspace_id: Uuid) -> Result<Vec<Uuid>>;
    async fn list_named_shops(&self, tenant_id: Uuid, names: &[String]) -> Result<Vec<Shop>>;
    async fn list_tracked_domains(&self, tenant_id: Uuid) -> Result<Vec<String>>;
    async fn list_shops(
        &self,
        reader: ShopReader,
        filter: &ShopFilter,
    ) -> Result<ItemPage<ShopSummary>>;
    async fn find_shop_summary(&self, reader: ShopReader, id: Uuid) -> Result<Option<ShopSummary>>;
    async fn list_shop_snapshots(&self, tenant_id: Uuid, id: Uuid) -> Result<Vec<ShopSnapshot>>;
    async fn list_price_drops(
        &self,
        _shop_ids: &[Uuid],
        _since: DateTime<Utc>,
    ) -> Result<Vec<PriceDrop>> {
        Ok(Vec::new())
    }
    async fn load_shop_figures(&self, _shop: &Shop) -> Result<ShopFigures> {
        Ok(ShopFigures::default())
    }
    async fn save_meta_page(&self, _handle: &str, _page_id: &str) -> Result<()> {
        Ok(())
    }
    async fn find_meta_page(&self, _handle: &str) -> Result<Option<String>> {
        Ok(None)
    }
    async fn save_tiktok_profile(&self, _profile: &TikTokProfile) -> Result<()> {
        Ok(())
    }
    async fn load_tiktok_figures(&self, handle: &str) -> Result<TikTokFigures> {
        Ok(TikTokFigures {
            handle: Some(handle.to_string()),
            ..TikTokFigures::default()
        })
    }
    async fn list_shop_products(
        &self,
        shop: &Shop,
        filter: &ShopProductFilter,
    ) -> Result<ItemPage<Product>>;
}
