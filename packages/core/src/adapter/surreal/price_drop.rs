use chrono::{DateTime, Utc};
use serde_json::json;
use uuid::Uuid;

use super::SurrealStore;
use crate::domain::port::Result;
use crate::domain::week_change::PriceDrop;

pub(super) const GIFT_WHERE: &str =
    "(price = 0 OR string::contains(string::lowercase(title), 'gift card') \
    OR string::contains(string::lowercase(title), 'free gift'))";

pub const IS_LOWER: &str = "(drop AND $since AND drop.at <= <datetime>$since \
    AND drop.at > <datetime>$since - 7d)";
const COUNT_DROPS: &str = "RETURN {
    LET $shop = (SELECT record::id(id) AS id, name \
        FROM ONLY type::record('shops', <uuid>$shop_id));
    IF !$shop { RETURN []; };
    LET $count = count(SELECT id FROM products WHERE shop_id = $shop_id \
        AND updated_at > <datetime>$since - 2d AND !IS_GIFT AND IS_LOWER);
    RETURN [{ shop_id: $shop.id, shop_name: $shop.name, since: $since, count: $count }];
}";

pub async fn load_price_drops(
    store: &SurrealStore,
    shop_ids: &[Uuid],
    since: DateTime<Utc>,
) -> Result<Vec<PriceDrop>> {
    let query = COUNT_DROPS
        .replace("IS_LOWER", IS_LOWER)
        .replace("IS_GIFT", GIFT_WHERE);
    let mut drops = Vec::new();
    for shop_id in shop_ids {
        let vars = json!({ "shop_id": shop_id, "since": since });
        let mut rows: Vec<PriceDrop> = store.load_rows(&query, vars).await?;
        drops.append(&mut rows);
    }
    Ok(drops)
}
