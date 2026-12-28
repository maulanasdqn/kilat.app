use async_trait::async_trait;
use uuid::Uuid;

use super::{lock, MemoryShopRepository};
use crate::domain::port::Result;
use crate::domain::shop_port::ProductStockRepository;

#[async_trait]
impl ProductStockRepository for MemoryShopRepository {
    async fn save_sold_out(&self, (tenant_id, id): (Uuid, Uuid), is_sold_out: bool) -> Result<()> {
        let mut rows = lock(&self.products);
        let found = rows
            .iter_mut()
            .find(|row| row.tenant_id == tenant_id && row.id == id);
        if let Some(row) = found {
            row.details.stock.is_sold_out = is_sold_out;
        }
        Ok(())
    }
}
