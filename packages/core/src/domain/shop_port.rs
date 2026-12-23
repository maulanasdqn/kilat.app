use async_trait::async_trait;
use uuid::Uuid;

use super::marketing::{Product, ProductDraft};
use super::port::Result;
use super::shop::{Shop, ShopDraft};

#[async_trait]
pub trait ShopRepository: Send + Sync {
    async fn save_shop(&self, tenant_id: Uuid, draft: &ShopDraft) -> Result<Shop>;
    async fn save_shop_product(&self, shop: &Shop, draft: &ProductDraft) -> Result<Product>;
    async fn find_shop(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Shop>>;
}
