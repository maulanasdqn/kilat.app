use serde_json::json;
use uuid::Uuid;

use super::SurrealStore;
use crate::domain::port::Result;
use crate::domain::week_change::PriceDrop;

const COUNT_DROPS: &str = "RETURN {
    LET $shop = (SELECT record::id(id) AS id, name, updated_at \
        FROM ONLY type::record('shops', <uuid>$shop_id));
    IF !$shop { RETURN []; };
    LET $rows = (SELECT id FROM products WHERE shop_id = $shop_id AND price > 0 \
        AND updated_at > time::now() - 2d AND price < (SELECT VALUE price FROM product_snapshots \
            WHERE product_id = <string>record::id($parent.id) \
            AND captured_at > time::now() - 9d AND captured_at <= time::now() - 7d \
            ORDER BY captured_at DESC LIMIT 1)[0]);
    RETURN [{ shop_id: $shop.id, shop_name: $shop.name, count: array::len($rows) }];
}";

pub async fn load_price_drops(store: &SurrealStore, shop_ids: &[Uuid]) -> Result<Vec<PriceDrop>> {
    let mut drops = Vec::new();
    for shop_id in shop_ids {
        let vars = json!({ "shop_id": shop_id });
        let mut rows: Vec<PriceDrop> = store.load_rows(COUNT_DROPS, vars).await?;
        drops.append(&mut rows);
    }
    Ok(drops)
}
