use async_trait::async_trait;
use serde_json::json;

use super::{SurrealShopRepository, ROW_FIELDS};
use crate::domain::marketing::Product;
use crate::domain::port::Result;
use crate::domain::product_colors::{get_first_fresh, list_color_changes, ColorRow};
use crate::domain::shop::Shop;
use crate::domain::shop_port::ProductColorRepository;
use crate::domain::text_fold::build_search_text;

const COLOR_LIMIT: usize = 24;
const LOAD_ROWS: &str = "SELECT record::id(id) AS id, title, price, currency, sales_rank, \
    sold_count, is_sold_out ?? false AS is_sold_out, is_extra_color ?? false AS is_extra_color, \
    color_count, from_price, created_at, updated_at FROM products WHERE shop_id = $shop_id";
const SAVE_CHANGES: &str = "FOR $row IN $rows { UPDATE type::record('products', <uuid>$row.id) \
    SET is_extra_color = $row.is_extra_color, color_count = $row.color_count, \
    from_price = $row.from_price RETURN NONE; };";
const COLOR_WHERE: &str = "shop_id = $shop_id AND title_text = $title_text \
    AND currency = $currency AND updated_at > <datetime>$first_fresh \
    AND id != type::record('products', <uuid>$id)";

#[async_trait]
impl ProductColorRepository for SurrealShopRepository {
    async fn save_colors(&self, shop: &Shop) -> Result<()> {
        let rows: Vec<ColorRow> = self
            .store
            .load_rows(LOAD_ROWS, json!({ "shop_id": shop.id }))
            .await?;
        let changes = list_color_changes(&rows);
        if changes.is_empty() {
            return Ok(());
        }
        let vars = json!({ "rows": changes });
        self.store.run(SAVE_CHANGES, vars).await
    }

    async fn list_other_colors(&self, product: &Product) -> Result<Vec<Product>> {
        let is_grouped = product.colors.is_extra_color || product.colors.color_count.is_some();
        let Some(shop_id) = product.shop_id.filter(|_| is_grouped) else {
            return Ok(Vec::new());
        };
        let query = format!(
            "SELECT {ROW_FIELDS}, sales_rank ?? 1000000 AS rank_order FROM products \
             WHERE {COLOR_WHERE} ORDER BY rank_order, created_at LIMIT {COLOR_LIMIT}"
        );
        let vars = json!({
            "id": product.id,
            "shop_id": shop_id,
            "title_text": build_search_text(&[Some(&product.details.title)]),
            "currency": product.details.currency,
            "first_fresh": get_first_fresh(product.updated_at),
        });
        self.store.load_rows(&query, vars).await
    }
}
