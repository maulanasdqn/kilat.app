use serde_json::{json, Value};
use uuid::Uuid;

use super::fit_query::{build_fit_vars, FIT_WHERE};
use super::price_drop::GIFT_WHERE;
use super::text_where::{build_near_where, build_text_where};
use super::{SurrealStore, ROW_FIELDS};
use crate::domain::list_page::ItemPage;
use crate::domain::marketing::Product;
use crate::domain::port::Result;
use crate::domain::product_list::{ProductFilter, ProductSort, NICHE_BEST_PLACES};

const PRODUCT_WHERE: &str = "tenant_id = $tenant_id AND (!$source OR source = $source) \
    AND (!$launched_after OR (launched_at AND launched_at > <datetime>$launched_after)) \
    AND (!$currency OR currency = $currency) \
    AND (!$hidden_shop OR shop_id != $hidden_shop) \
    AND !(source IN $hidden_sources) AND !is_extra_color";
const PRODUCT_TEXTS: [&str; 2] = ["title_text", "shop_text"];
const IS_NICHE_BEST: &str =
    "sales_rank > 0 AND sales_rank <= $best_places AND shop_id IN $niche_shops";
const PRODUCT_EXTRA: &str = "sold_count ?? -1 AS sold_rank, sales_rank ?? 999999 AS place_order, price ?? -1 AS price_high, \
    from_price ?? price ?? 999999999999 AS price_low, \
    launched_at ?? d'1970-01-01T00:00:00Z' AS launched_order, \
    shop_id IN $fit_shops AS is_followed, currency = $late_currency AS is_late, \
    IF launched_at THEN duration::days(time::now() - launched_at) END AS age_days, \
    IF updated_at > time::now() - 7d THEN place_move END AS place_move";

async fn find_first_sort(
    store: &SurrealStore,
    filter: &ProductFilter,
    vars: &Value,
) -> Result<(ProductSort, i64)> {
    for sort in filter.sort.list_steps() {
        let condition = build_product_where(filter, sort);
        let query = format!("RETURN count(SELECT id FROM products WHERE {condition})");
        let total = store.load_count(&query, vars.clone()).await?;
        if total > 0 {
            return Ok((sort, total));
        }
    }
    Ok((filter.sort, 0))
}

async fn find_page_sort(
    store: &SurrealStore,
    filter: &ProductFilter,
    vars: &Value,
) -> Result<(ProductSort, i64)> {
    let mut named_vars = vars.clone();
    named_vars["niche_shops"] = json!([]);
    let (sort, total) = find_first_sort(store, filter, &named_vars).await?;
    if filter.niche_shops.is_empty() {
        return Ok((sort, total));
    }
    if total == 0 {
        return find_first_sort(store, filter, vars).await;
    }
    let condition = build_product_where(filter, sort);
    let query = format!("RETURN count(SELECT id FROM products WHERE {condition})");
    Ok((sort, store.load_count(&query, vars.clone()).await?))
}

pub async fn load_product_page(
    store: &SurrealStore,
    tenant_id: Uuid,
    filter: &ProductFilter,
) -> Result<ItemPage<Product>> {
    let list = &filter.list;
    let mut vars = json!({
        "tenant_id": tenant_id,
        "source": list.source,
        "words": list.get_search_words(),
        "launched_after": filter.launched_after,
        "currency": filter.currency,
        "hidden_sources": filter.hidden_sources,
        "hidden_shop": filter.hidden_shop,
        "niche_shops": filter.niche_shops,
        "best_places": NICHE_BEST_PLACES,
        "late_currency": filter.late_currency,
        "limit": list.per_page,
        "offset": list.offset(),
    });
    let fit_vars = build_fit_vars(store, tenant_id, filter.fit.as_ref()).await?;
    if let (Some(vars), Value::Object(fit_vars)) = (vars.as_object_mut(), fit_vars) {
        vars.extend(fit_vars);
    }
    let (sort, total) = find_page_sort(store, filter, &vars).await?;
    let condition = build_product_where(filter, sort);
    let order = get_product_order(sort);
    let near_order = get_near_order(filter, sort);
    let text_where = build_text_where(&PRODUCT_TEXTS, list);
    let rows_query = format!(
        "SELECT {ROW_FIELDS}, {PRODUCT_EXTRA}, !(true{text_where}) AS is_near, \
         IF true{text_where} THEN 0 ELSE sales_rank END AS near_place FROM products WHERE {condition} \
         ORDER BY is_followed DESC, is_late, is_near, {near_order}{order} LIMIT $limit START $offset"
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

fn build_product_where(filter: &ProductFilter, sort: ProductSort) -> String {
    let text_where = build_text_where(&PRODUCT_TEXTS, &filter.list);
    let sort_where = get_sort_where(sort);
    let fit_where = filter.fit.as_ref().map_or("", |_| FIT_WHERE);
    let text_where = build_near_where(&text_where, IS_NICHE_BEST);
    format!("{PRODUCT_WHERE}{sort_where}{text_where} AND !{GIFT_WHERE}{fit_where}")
}

fn get_near_order(filter: &ProductFilter, sort: ProductSort) -> &'static str {
    if filter.has_place_order(sort) {
        return "near_place, ";
    }
    ""
}

fn get_sort_where(sort: ProductSort) -> &'static str {
    match sort {
        ProductSort::Climbing => " AND move_score > 0 AND updated_at > time::now() - 7d",
        ProductSort::Place => " AND sales_rank > 0 AND updated_at > time::now() - 7d",
        _ => "",
    }
}

fn get_product_order(sort: ProductSort) -> &'static str {
    match sort {
        ProductSort::Sold => "sold_rank DESC, place_order, updated_at DESC",
        ProductSort::Climbing => "move_score DESC, sales_rank, updated_at DESC",
        ProductSort::Place => "sales_rank, updated_at DESC",
        ProductSort::Newest => "launched_order DESC, updated_at DESC",
        ProductSort::PriceHigh => "currency, price_high DESC, updated_at DESC",
        ProductSort::PriceLow => "currency, price_low, updated_at DESC",
    }
}
