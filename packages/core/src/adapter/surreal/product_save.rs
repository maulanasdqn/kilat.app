use chrono::Utc;
use serde_json::json;
use uuid::Uuid;

use super::{SurrealStore, ROW_FIELDS};
use crate::domain::marketing::{Product, ProductDraft};
use crate::domain::port::Result;
use crate::domain::product_place::{PlaceHistory, ProductMove, MIN_PLACED_PRODUCTS};
use crate::domain::text_fold::build_search_text;

const SAVE_PRODUCT: &str = "LET $old = (SELECT id, price, lowest_price, currency, drop, sold_out_at, back FROM products \
        WHERE tenant_id = $tenant_id AND source_url = $draft.source_url LIMIT 1)[0]; \
    LET $has_price = $draft.price > 0 AND $old.currency = $draft.currency; \
    LET $was = $old.lowest_price ?? IF $draft.has_more_prices { 0 } ELSE { $old.price ?? 0 }; \
    LET $is_lower = $was > ($draft.lowest_price ?? $draft.price); \
    LET $drop = IF !$has_price { NONE } \
        ELSE IF $is_lower AND ($old.price ?? 0) > $draft.price { { price: $old.price, at: time::now() } } \
        ELSE IF ($old.drop.price ?? 0) > $draft.price { $old.drop } ELSE { NONE }; \
    LET $sold_out_at = IF $draft.is_sold_out { $old.sold_out_at ?? time::now() } ELSE { NONE }; \
    LET $back = IF $draft.is_sold_out { NONE } \
        ELSE IF $old.sold_out_at AND time::now() - $old.sold_out_at >= 3d \
        { { sold_days: duration::days(time::now() - $old.sold_out_at), at: time::now() } } \
        ELSE { $old.back }; \
    LET $saved = UPSERT ONLY ($old.id ?? type::record('products', rand::uuid::v4())) SET \
        image_key = IF image_url = $draft.image_url THEN image_key END, \
        tenant_id = $tenant_id, source = $draft.source, source_url = $draft.source_url, \
        title = $draft.title, title_text = $title_text, shop_text = $shop_text, price = $draft.price, drop = $drop, currency = $draft.currency, \
        sold_count = $draft.sold_count, rating = $draft.rating, shop_name = $draft.shop_name, \
        image_url = $draft.image_url, description = $draft.description, \
        sales_rank = $draft.sales_rank, is_sold_out = $draft.is_sold_out, sold_out_at = $sold_out_at, back = $back, \
        has_more_prices = $draft.has_more_prices, lowest_price = $draft.lowest_price, \
        place_move = $place_move ?? NULL, move_score = $move_score, \
        launched_at = IF $draft.launched_at THEN <datetime>$draft.launched_at \
            ELSE launched_at ?? NULL END, \
        shop_id = $shop_id ?? shop_id ?? NULL, \
        created_at = created_at ?? time::now(), updated_at = time::now(); \
    CREATE type::record('product_snapshots', rand::uuid::v4()) SET \
        product_id = <string>record::id($saved.id), price = $saved.price, \
        sold_count = $saved.sold_count, sales_rank = $saved.sales_rank, \
        lowest_price = $saved.lowest_price, \
        captured_at = time::now();";

const LOAD_HISTORY: &str = "LET $row = (SELECT id, created_at, launched_at FROM products \
        WHERE tenant_id = $tenant_id AND source_url = $source_url LIMIT 1)[0]; \
    LET $product_id = IF $row { <string>record::id($row.id) } ELSE { '' }; \
    LET $old = (SELECT sales_rank, captured_at FROM product_snapshots \
        WHERE product_id = $product_id AND captured_at > time::now() - 8d \
        AND captured_at < time::now() - 20h AND sales_rank ORDER BY captured_at LIMIT 1)[0]; \
    RETURN { \
        place_before: $old.sales_rank, \
        placed_count: count(SELECT id FROM products WHERE shop_id = $shop_id AND sales_rank > 0 \
            LIMIT $limit), \
        seen_at: $row.created_at, \
        launched_at: IF $launched_at THEN <datetime>$launched_at ELSE $row.launched_at END, \
        shop_since: type::record('shops', <uuid>$shop_id).created_at \
    };";

#[derive(Debug, Clone, Copy)]
pub struct ProductOwner {
    pub tenant_id: Uuid,
    pub shop_id: Option<Uuid>,
}

async fn find_place_move(
    store: &SurrealStore,
    owner: ProductOwner,
    draft: &ProductDraft,
) -> Result<Option<ProductMove>> {
    let (Some(shop_id), Some(place)) = (owner.shop_id, draft.sales_rank) else {
        return Ok(None);
    };
    let vars = json!({
        "tenant_id": owner.tenant_id,
        "shop_id": shop_id,
        "source_url": draft.source_url,
        "launched_at": draft.launched_at,
        "limit": MIN_PLACED_PRODUCTS,
    });
    let history: Option<PlaceHistory> = store.find_row(LOAD_HISTORY, vars).await?;
    Ok(history.and_then(|found| found.find_move(Some(place), Utc::now())))
}

pub async fn save_product_row(
    store: &SurrealStore,
    owner: ProductOwner,
    draft: &ProductDraft,
) -> Result<Product> {
    let place_move = find_place_move(store, owner, draft).await?;
    let query = format!("{SAVE_PRODUCT} SELECT {ROW_FIELDS} FROM ONLY $saved.id;");
    let vars = json!({
        "tenant_id": owner.tenant_id,
        "shop_id": owner.shop_id,
        "draft": draft,
        "place_move": place_move,
        "move_score": place_move.map(ProductMove::get_score),
        "title_text": build_search_text(&[Some(&draft.title)]),
        "shop_text": build_search_text(&[draft.shop_name.as_deref()]),
    });
    let saved = store.find_row(&query, vars).await?;
    saved.ok_or_else(|| anyhow::anyhow!("SurrealDB returned no product row.").into())
}
