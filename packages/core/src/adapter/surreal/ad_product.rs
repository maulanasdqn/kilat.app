use serde_json::json;

use super::super::{SurrealStore, ROW_FIELDS};
use crate::domain::marketing::{Ad, Product};
use crate::domain::port::Result;
use crate::domain::product_change::{find_ad_product, find_ad_product_path};

pub(super) async fn load_ad_product(store: &SurrealStore, ad: &Ad) -> Result<Option<Product>> {
    let (Some(shop_id), Some(path)) = (ad.shop_id, find_ad_product_path(ad)) else {
        return Ok(None);
    };
    let query = format!(
        "SELECT {ROW_FIELDS} FROM products WHERE tenant_id = $tenant_id AND shop_id = $shop_id \
         AND string::contains(string::lowercase(source_url), $path) ORDER BY updated_at DESC"
    );
    let vars = json!({ "tenant_id": ad.tenant_id, "shop_id": shop_id, "path": path });
    let products = store.load_rows(&query, vars).await?;
    Ok(find_ad_product(ad, products))
}
