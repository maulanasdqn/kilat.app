use serde_json::json;
use uuid::Uuid;

use super::text_where::build_text_where;
use super::{SurrealStore, GIFT_WHERE, ROW_FIELDS};
use crate::domain::list_page::ItemPage;
use crate::domain::marketing::Product;
use crate::domain::port::Result;
use crate::domain::product_list::{ProductFilter, ProductSort};

const PRODUCT_WHERE: &str = "tenant_id = $tenant_id AND (!$source OR source = $source) \
    AND (!$launched_after OR (launched_at AND launched_at > <datetime>$launched_after)) \
    AND (!$currency OR currency = $currency) \
    AND !(source IN $hidden_sources)";
const PRODUCT_TEXTS: [&str; 2] = ["title", "shop_name"];
const PRODUCT_EXTRA: &str = "sold_count ?? -1 AS sold_rank, price ?? -1 AS price_high, \
    price ?? 999999999999 AS price_low, \
    launched_at ?? d'1970-01-01T00:00:00Z' AS launched_order, \
    IF launched_at THEN duration::days(time::now() - launched_at) END AS age_days";

pub async fn load_product_page(
    store: &SurrealStore,
    tenant_id: Uuid,
    filter: &ProductFilter,
) -> Result<ItemPage<Product>> {
    let list = &filter.list;
    let vars = json!({
        "tenant_id": tenant_id,
        "source": list.source,
        "words": list.get_search_words(),
        "launched_after": filter.launched_after,
        "currency": filter.currency,
        "hidden_sources": filter.hidden_sources,
        "limit": list.per_page,
        "offset": list.offset(),
    });
    let condition = build_product_where(filter);
    let count_query = format!("RETURN count(SELECT id FROM products WHERE {condition})");
    let total = store.load_count(&count_query, vars.clone()).await?;
    let order = get_product_order(filter.sort);
    let rows_query = format!(
        "SELECT {ROW_FIELDS}, {PRODUCT_EXTRA} FROM products WHERE {condition} \
         ORDER BY {order} LIMIT $limit START $offset"
    );
    let items = store.load_rows(&rows_query, vars).await?;
    Ok(ItemPage { items, total })
}

pub async fn load_currencies(
    store: &SurrealStore,
    tenant_id: Uuid,
    filter: &ProductFilter,
) -> Result<Vec<String>> {
    let query = format!(
        "SELECT VALUE currency FROM (SELECT currency, count() AS total FROM products \
         WHERE tenant_id = $tenant_id AND (!$source OR source = $source) \
         AND !(source IN $hidden_sources) AND !{GIFT_WHERE} \
         GROUP BY currency ORDER BY total DESC)"
    );
    let vars = json!({
        "tenant_id": tenant_id,
        "source": filter.list.source,
        "hidden_sources": filter.hidden_sources,
    });
    store.load_rows(&query, vars).await
}

fn build_product_where(filter: &ProductFilter) -> String {
    let text_where = build_text_where(&PRODUCT_TEXTS, &filter.list);
    format!("{PRODUCT_WHERE}{text_where} AND !{GIFT_WHERE}")
}

fn get_product_order(sort: ProductSort) -> &'static str {
    match sort {
        ProductSort::Sold => "sold_rank DESC, updated_at DESC",
        ProductSort::Newest => "launched_order DESC, updated_at DESC",
        ProductSort::PriceHigh => "currency, price_high DESC, updated_at DESC",
        ProductSort::PriceLow => "currency, price_low, updated_at DESC",
    }
}
