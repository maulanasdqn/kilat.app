use serde_json::{json, Value};
use uuid::Uuid;

use super::fit_query::load_near_shops;
use super::niche_query::load_niche_shops;
use super::price_drop::GIFT_WHERE;
use super::price_drop::IS_LOWER;
use super::shop_order::{sort_shop_keys, ShopOrder};
use super::shop_stats::load_shop_stats;
use super::text_where::{build_near_where, build_text_where};
use super::{SurrealStore, ROW_FIELDS};
use crate::domain::list_page::{ItemPage, ListFilter};
use crate::domain::marketing::Product;
use crate::domain::port::Result;
use crate::domain::shop::{Shop, ShopReader};
use crate::domain::shop_list::{ShopFilter, ShopProductFilter, ShopProductSort, ShopSummary};

const SHOP_WHERE: &str = "tenant_id = $tenant_id AND (!$country OR country = $country) \
    AND (!$niche OR $niche IN niches) AND (!$tracked_only OR <string>record::id(id) IN $tracked) \
    AND !(domain IN $hidden_domains) AND ($near_shops IS NULL OR <string>record::id(id) IN $near_shops) \
    AND (!$opened_after OR opened_at > <datetime>$opened_after)";
const SHOP_TEXTS: [&str; 1] = ["search_text"];
const IS_NICHE_SHOP: &str = "<string>record::id(id) IN $niche_shops";
const SHOP_PRODUCT_WHERE: &str = "tenant_id = $tenant_id AND shop_id = $shop_id";

fn get_product_order(sort: ShopProductSort) -> &'static str {
    match sort {
        ShopProductSort::Rank => "rank_order, launch_order DESC, id",
        ShopProductSort::Newest => "launch_order DESC",
        ShopProductSort::PriceHigh => "price_high DESC",
        ShopProductSort::PriceLow => "price_low",
        ShopProductSort::Lower => "drop_order, rank_order, launch_order DESC",
        ShopProductSort::Open => "stock_order, rank_order, launch_order DESC, id",
    }
}

fn build_page_vars(list: &ListFilter, mut vars: Value) -> Value {
    vars["words"] = json!(list.get_search_words());
    vars["limit"] = json!(list.per_page);
    vars["offset"] = json!(list.offset());
    vars
}

pub async fn load_tracked_ids(store: &SurrealStore, workspace_id: Uuid) -> Result<Vec<Uuid>> {
    let query = "SELECT VALUE shop_id FROM shop_follows WHERE tenant_id = $tenant_id";
    store
        .load_rows(query, json!({ "tenant_id": workspace_id }))
        .await
}

async fn load_summaries(
    store: &SurrealStore,
    vars: Value,
    order: &[Uuid],
) -> Result<Vec<ShopSummary>> {
    let query = format!(
        "SELECT {ROW_FIELDS}, <string>record::id(id) IN $tracked AS is_tracked FROM \
         $ids.map(|$id: any| type::record('shops', <uuid>$id)) WHERE tenant_id = $tenant_id"
    );
    let mut query_vars = vars;
    query_vars["ids"] = json!(order);
    let mut shops: Vec<Shop> = store.load_rows(&query, query_vars).await?;
    shops.sort_by_key(|shop| order.iter().position(|id| *id == shop.id));
    load_shop_stats(store, shops).await
}

pub async fn load_shop_page(
    store: &SurrealStore,
    reader: ShopReader,
    filter: &ShopFilter,
) -> Result<ItemPage<ShopSummary>> {
    let near_shops = match &filter.fit {
        Some(matcher) => load_near_shops(store, reader.catalog_id, matcher).await?,
        None => Value::Null,
    };
    let vars = json!({
        "tenant_id": reader.catalog_id,
        "tracked": load_tracked_ids(store, reader.workspace_id).await?,
        "near_shops": near_shops,
        "country": filter.country,
        "niche": filter.niche,
        "tracked_only": filter.is_tracked_only,
        "hidden_domains": filter.hidden_domains,
        "opened_after": filter.opened_after,
        "words": filter.list.get_search_words(),
        "niche_shops": load_niche_shops(store, reader.catalog_id, &filter.list).await?,
    });
    let query = format!(
        "SELECT record::id(id) AS id, product_count, opened_at, updated_at \
         FROM shops WHERE {SHOP_WHERE}{}",
        build_near_where(&build_text_where(&SHOP_TEXTS, &filter.list), IS_NICHE_SHOP)
    );
    let keys = store.load_rows(&query, vars.clone()).await?;
    let total = i64::try_from(keys.len()).unwrap_or(i64::MAX);
    let order = ShopOrder {
        catalog_id: reader.catalog_id,
        sort: filter.sort,
    };
    let sorted = sort_shop_keys(store, keys, order).await?;
    let skip = usize::try_from(filter.list.offset()).unwrap_or(0);
    let take = usize::try_from(filter.list.per_page).unwrap_or(0);
    let ids: Vec<Uuid> = sorted.into_iter().skip(skip).take(take).collect();
    let items = load_summaries(store, vars, &ids).await?;
    Ok(ItemPage { items, total })
}

pub async fn find_shop_summary(
    store: &SurrealStore,
    reader: ShopReader,
    id: Uuid,
) -> Result<Option<ShopSummary>> {
    let vars = json!({
        "tenant_id": reader.catalog_id,
        "tracked": load_tracked_ids(store, reader.workspace_id).await?,
    });
    let found = load_summaries(store, vars, &[id]).await?;
    Ok(found.into_iter().next())
}

pub async fn load_shop_products(
    store: &SurrealStore,
    shop: &Shop,
    filter: &ShopProductFilter,
) -> Result<ItemPage<Product>> {
    let base = json!({
        "tenant_id": shop.tenant_id, "shop_id": shop.id, "since": filter.since,
    });
    let vars = build_page_vars(&filter.list, base);
    let text_where = build_text_where(&["title_text"], &filter.list);
    let color_where = if filter.has_all_colors {
        ""
    } else {
        " AND !is_extra_color"
    };
    let condition = format!("{SHOP_PRODUCT_WHERE}{color_where}{text_where} AND !{GIFT_WHERE}");
    let count_query = format!("RETURN count(SELECT id FROM products WHERE {condition})");
    let total = store.load_count(&count_query, vars.clone()).await?;
    let rows_query = format!(
        "SELECT {ROW_FIELDS}, IF {IS_LOWER} THEN drop.price END AS was_price, \
         IF {IS_LOWER} THEN 0 ELSE 1 END AS drop_order, \
         sales_rank ?? 1000000 AS rank_order, IF is_sold_out THEN 1 ELSE 0 END AS stock_order, \
         launched_at ?? d'1970-01-01T00:00:00Z' AS launch_order, price ?? -1 AS price_high, \
         price ?? 999999999999 AS price_low, \
         IF launched_at THEN duration::days(time::now() - launched_at) END AS age_days \
         FROM products WHERE {condition} ORDER BY {} LIMIT $limit START $offset",
        get_product_order(filter.sort)
    );
    let items = store.load_rows(&rows_query, vars).await?;
    Ok(ItemPage { items, total })
}
