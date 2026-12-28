use async_trait::async_trait;

use super::{lock, MemoryShopRepository};
use crate::domain::marketing::Product;
use crate::domain::port::Result;
use crate::domain::product_colors::{list_color_changes, ColorRow};
use crate::domain::shop::Shop;
use crate::domain::shop_port::ProductColorRepository;

#[async_trait]
impl ProductColorRepository for MemoryShopRepository {
    async fn save_colors(&self, shop: &Shop) -> Result<()> {
        let mut products = lock(&self.products);
        let owned = products.iter().filter(|row| row.shop_id == Some(shop.id));
        let rows: Vec<ColorRow> = owned.map(ColorRow::from).collect();
        for change in list_color_changes(&rows) {
            for row in products.iter_mut().filter(|row| row.id == change.id) {
                row.colors = change.colors;
            }
        }
        Ok(())
    }

    async fn list_other_colors(&self, product: &Product) -> Result<Vec<Product>> {
        let is_grouped = product.colors.is_extra_color || product.colors.color_count.is_some();
        let is_other = |row: &&Product| {
            let is_same_shop = row.shop_id == product.shop_id;
            let is_same_name = row.details.title == product.details.title;
            is_grouped && is_same_shop && is_same_name && row.id != product.id
        };
        let products = lock(&self.products);
        Ok(products.iter().filter(is_other).cloned().collect())
    }
}
