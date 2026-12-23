use serde_json::json;
use uuid::Uuid;

use super::{SurrealStore, ROW_FIELDS};
use crate::domain::marketing::{Product, ProductDraft};
use crate::domain::port::Result;

const SAVE_PRODUCT: &str = "LET $found = (SELECT VALUE id FROM products \
        WHERE tenant_id = $tenant_id AND source_url = $draft.source_url LIMIT 1)[0]; \
    LET $saved = UPSERT ONLY ($found ?? type::record('products', rand::uuid::v4())) SET \
        image_key = IF image_url = $draft.image_url THEN image_key END, \
        tenant_id = $tenant_id, source = $draft.source, source_url = $draft.source_url, \
        title = $draft.title, price = $draft.price, currency = $draft.currency, \
        sold_count = $draft.sold_count, rating = $draft.rating, shop_name = $draft.shop_name, \
        image_url = $draft.image_url, description = $draft.description, \
        sales_rank = $draft.sales_rank, \
        launched_at = IF $draft.launched_at THEN <datetime>$draft.launched_at \
            ELSE launched_at ?? NULL END, \
        shop_id = $shop_id ?? shop_id ?? NULL, \
        created_at = created_at ?? time::now(), updated_at = time::now(); \
    CREATE type::record('product_snapshots', rand::uuid::v4()) SET \
        product_id = <string>record::id($saved.id), price = $saved.price, \
        sold_count = $saved.sold_count, sales_rank = $saved.sales_rank, \
        captured_at = time::now();";

#[derive(Debug, Clone, Copy)]
pub struct ProductOwner {
    pub tenant_id: Uuid,
    pub shop_id: Option<Uuid>,
}

pub async fn save_product_row(
    store: &SurrealStore,
    owner: ProductOwner,
    draft: &ProductDraft,
) -> Result<Product> {
    let query = format!("{SAVE_PRODUCT} SELECT {ROW_FIELDS} FROM ONLY $saved.id;");
    let vars = json!({ "tenant_id": owner.tenant_id, "shop_id": owner.shop_id, "draft": draft });
    let saved = store.find_row(&query, vars).await?;
    saved.ok_or_else(|| anyhow::anyhow!("SurrealDB returned no product row.").into())
}
