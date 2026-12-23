use async_trait::async_trait;
use serde_json::json;
use uuid::Uuid;

use super::product_save::{save_product_row, ProductOwner};
use super::{SurrealStore, ROW_FIELDS};
use crate::domain::marketing::{Product, ProductDraft};
use crate::domain::port::Result;
use crate::domain::shop::{Shop, ShopDraft};
use crate::domain::shop_port::ShopRepository;

const SAVE_SHOP: &str = "LET $found = (SELECT VALUE id FROM shops \
        WHERE tenant_id = $tenant_id AND domain = $draft.domain LIMIT 1)[0]; \
    LET $saved = UPSERT ONLY ($found ?? type::record('shops', rand::uuid::v4())) SET \
        tenant_id = $tenant_id, source = $draft.source, domain = $draft.domain, \
        name = $draft.name, currency = $draft.currency, country = $draft.country, \
        description = $draft.description, product_count = $draft.product_count, \
        ship_country_count = $draft.ship_country_count, \
        created_at = created_at ?? time::now(), updated_at = time::now(); \
    CREATE type::record('shop_snapshots', rand::uuid::v4()) SET \
        shop_id = <string>record::id($saved.id), product_count = $saved.product_count, \
        captured_at = time::now();";

pub struct SurrealShopRepository {
    store: SurrealStore,
}

impl SurrealShopRepository {
    pub fn new(store: SurrealStore) -> Self {
        Self { store }
    }
}

#[async_trait]
impl ShopRepository for SurrealShopRepository {
    async fn save_shop(&self, tenant_id: Uuid, draft: &ShopDraft) -> Result<Shop> {
        let query = format!("{SAVE_SHOP} SELECT {ROW_FIELDS} FROM ONLY $saved.id;");
        let vars = json!({ "tenant_id": tenant_id, "draft": draft });
        let saved = self.store.find_row(&query, vars).await?;
        saved.ok_or_else(|| anyhow::anyhow!("SurrealDB returned no shop row.").into())
    }

    async fn save_shop_product(&self, shop: &Shop, draft: &ProductDraft) -> Result<Product> {
        let owner = ProductOwner { tenant_id: shop.tenant_id, shop_id: Some(shop.id) };
        save_product_row(&self.store, owner, draft).await
    }

    async fn find_shop(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Shop>> {
        let query = format!(
            "SELECT {ROW_FIELDS} FROM type::record('shops', <uuid>$id) WHERE tenant_id = $tenant_id"
        );
        let vars = json!({ "id": id, "tenant_id": tenant_id });
        self.store.find_row(&query, vars).await
    }
}
