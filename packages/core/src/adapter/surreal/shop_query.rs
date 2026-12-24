use serde_json::{json, Value};
use uuid::Uuid;

use super::{SurrealStore, GIFT_WHERE, ROW_FIELDS};
use crate::domain::list_page::{ItemPage, ListFilter};
use crate::domain::marketing::Product;
use crate::domain::port::Result;
use crate::domain::shop::{Shop, ShopReader};
use crate::domain::shop_list::{
    ShopFilter, ShopProductFilter, ShopProductSort, ShopSort, ShopSummary,
};

const SHOP_KEY: &str = "<string>record::id($parent.id)";
const TOP_PRODUCT_LIMIT: u32 = 4;
const READ_LIMIT: u32 = 250;
const SHOP_WHERE: &str = "tenant_id = $tenant_id AND (!$country OR country = $country) \
    AND (!$niche OR $niche IN niches) AND (!$tracked_only OR <string>record::id(id) IN $tracked) \
    AND (!$opened_after OR opened_at > <datetime>$opened_after) \
    AND (!$search OR string::contains(string::lowercase(name), $search) \
        OR string::contains(domain, $search))";
const SHOP_PRODUCT_WHERE: &str = "tenant_id = $tenant_id AND shop_id = $shop_id \
    AND (!$search OR string::contains(string::lowercase(title), $search))";

fn build_summary_fields() -> String {
    format!(
        "{ROW_FIELDS}, <string>record::id(id) IN $tracked AS is_tracked, \
         count((SELECT id FROM products WHERE shop_id = {SHOP_KEY} \
            AND launched_at > time::now() - 30d)) AS launch_count, \
         count((SELECT id FROM products WHERE shop_id = {SHOP_KEY} AND sales_rank)) AS ranked_count, \
         (SELECT VALUE $parent.product_count - product_count FROM shop_snapshots \
            WHERE shop_id = {SHOP_KEY} AND product_count >= 0 AND $parent.product_count >= 0 \
            AND captured_at > time::now() - 30d AND captured_at < $parent.updated_at - 1d \
            ORDER BY captured_at LIMIT 1)[0] AS product_change, \
         (SELECT VALUE total FROM (SELECT count() AS total FROM ads \
            WHERE tenant_id = $parent.tenant_id \
            AND landing_domain = string::replace($parent.domain, 'www.', '') GROUP ALL) \
            WHERE total > 0)[0] AS ad_count, \
         IF opened_at AND count((SELECT id FROM products WHERE shop_id = {SHOP_KEY} \
            LIMIT {READ_LIMIT})) < {READ_LIMIT} \
            THEN duration::days(time::now() - opened_at) END AS age_days, \
         opened_at ?? d'1970-01-01T00:00:00Z' AS opened_order, \
         (SELECT record::id(id) AS id, title, price, currency, image_url, image_key, source_url, \
            sales_rank, launched_at, sales_rank ?? 1000000 AS rank_order FROM products \
            WHERE shop_id = {SHOP_KEY} AND !{GIFT_WHERE} ORDER BY rank_order, launched_at DESC \
            LIMIT {TOP_PRODUCT_LIMIT}) AS top_products"
    )
}

fn get_shop_order(sort: ShopSort) -> &'static str {
    match sort {
        ShopSort::Recent => "updated_at DESC",
        ShopSort::Products => "product_count DESC",
        ShopSort::Launches => "launch_count DESC, updated_at DESC",
        ShopSort::Growth => "product_change DESC, updated_at DESC",
        ShopSort::Ads => "ad_count DESC, updated_at DESC",
        ShopSort::Newest => "opened_order DESC, updated_at DESC",
    }
}

fn get_product_order(sort: ShopProductSort) -> &'static str {
    match sort {
        ShopProductSort::Rank => "rank_order, launch_order DESC",
        ShopProductSort::Newest => "launch_order DESC",
        ShopProductSort::PriceHigh => "price_order DESC",
        ShopProductSort::PriceLow => "price_order",
    }
}

fn build_page_vars(list: &ListFilter, mut vars: Value) -> Value {
    vars["search"] = json!(list.search.as_deref().map(str::to_lowercase));
    vars["limit"] = json!(list.per_page);
    vars["offset"] = json!(list.offset());
    vars
}

async fn load_tracked_ids(store: &SurrealStore, workspace_id: Uuid) -> Result<Vec<String>> {
    let query = "SELECT VALUE shop_id FROM shop_follows WHERE tenant_id = $tenant_id";
    store
        .load_rows(query, json!({ "tenant_id": workspace_id }))
        .await
}

pub async fn load_shop_page(
    store: &SurrealStore,
    reader: ShopReader,
    filter: &ShopFilter,
) -> Result<ItemPage<ShopSummary>> {
    let base = json!({
        "tenant_id": reader.catalog_id,
        "tracked": load_tracked_ids(store, reader.workspace_id).await?,
        "country": filter.country,
        "niche": filter.niche,
        "tracked_only": filter.is_tracked_only,
        "opened_after": filter.opened_after,
    });
    let vars = build_page_vars(&filter.list, base);
    let count_query = format!("RETURN count(SELECT id FROM shops WHERE {SHOP_WHERE})");
    let total = store.load_count(&count_query, vars.clone()).await?;
    let rows_query = format!(
        "SELECT {} FROM shops WHERE {SHOP_WHERE} ORDER BY {} LIMIT $limit START $offset",
        build_summary_fields(),
        get_shop_order(filter.sort)
    );
    let items = store.load_rows(&rows_query, vars).await?;
    Ok(ItemPage { items, total })
}

pub async fn find_shop_summary(
    store: &SurrealStore,
    reader: ShopReader,
    id: Uuid,
) -> Result<Option<ShopSummary>> {
    let query = format!(
        "SELECT {} FROM type::record('shops', <uuid>$id) WHERE tenant_id = $tenant_id",
        build_summary_fields()
    );
    let vars = json!({
        "id": id,
        "tenant_id": reader.catalog_id,
        "tracked": load_tracked_ids(store, reader.workspace_id).await?,
    });
    store.find_row(&query, vars).await
}

pub async fn load_shop_products(
    store: &SurrealStore,
    shop: &Shop,
    filter: &ShopProductFilter,
) -> Result<ItemPage<Product>> {
    let base = json!({ "tenant_id": shop.tenant_id, "shop_id": shop.id });
    let vars = build_page_vars(&filter.list, base);
    let count_query = format!("RETURN count(SELECT id FROM products WHERE {SHOP_PRODUCT_WHERE})");
    let total = store.load_count(&count_query, vars.clone()).await?;
    let rows_query = format!(
        "SELECT {ROW_FIELDS}, sales_rank ?? 1000000 AS rank_order, \
         launched_at ?? d'1970-01-01T00:00:00Z' AS launch_order, price ?? 0 AS price_order \
         FROM products WHERE {SHOP_PRODUCT_WHERE} ORDER BY {} LIMIT $limit START $offset",
        get_product_order(filter.sort)
    );
    let items = store.load_rows(&rows_query, vars).await?;
    Ok(ItemPage { items, total })
}
