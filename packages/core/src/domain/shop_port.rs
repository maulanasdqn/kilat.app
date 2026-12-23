use async_trait::async_trait;
use uuid::Uuid;

use super::list_page::ItemPage;
use super::marketing::{Product, ProductDraft};
use super::port::Result;
use super::shop::{Shop, ShopDraft, ShopSnapshot, ShopTracking};
use super::shop_list::{ShopFilter, ShopProductFilter, ShopSummary};

#[async_trait]
pub trait ShopRepository: Send + Sync {
    async fn save_shop(&self, tenant_id: Uuid, draft: &ShopDraft) -> Result<Shop>;
    async fn save_shop_product(&self, shop: &Shop, draft: &ProductDraft) -> Result<Product>;
    async fn find_shop(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Shop>>;
    async fn save_shop_tracking(&self, shop: &Shop, tracking: ShopTracking) -> Result<Shop>;
    async fn list_tracked_domains(&self, tenant_id: Uuid) -> Result<Vec<String>>;
    async fn list_shops(
        &self,
        tenant_id: Uuid,
        filter: &ShopFilter,
    ) -> Result<ItemPage<ShopSummary>>;
    async fn find_shop_summary(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<ShopSummary>>;
    async fn list_shop_snapshots(&self, tenant_id: Uuid, id: Uuid) -> Result<Vec<ShopSnapshot>>;
    async fn list_shop_products(
        &self,
        shop: &Shop,
        filter: &ShopProductFilter,
    ) -> Result<ItemPage<Product>>;
}
