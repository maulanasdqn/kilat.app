use async_trait::async_trait;
use serde_json::json;
use uuid::Uuid;

use super::SurrealShopRepository;
use crate::domain::port::Result;
use crate::domain::shop_port::ProductStockRepository;

const SAVE_SOLD_OUT: &str = "UPDATE type::record('products', <uuid>$id) \
    SET is_sold_out = $is_sold_out WHERE tenant_id = $tenant_id RETURN NONE";

#[async_trait]
impl ProductStockRepository for SurrealShopRepository {
    async fn save_sold_out(&self, (tenant_id, id): (Uuid, Uuid), is_sold_out: bool) -> Result<()> {
        let vars = json!({ "id": id, "tenant_id": tenant_id, "is_sold_out": is_sold_out });
        self.store.run(SAVE_SOLD_OUT, vars).await
    }
}
