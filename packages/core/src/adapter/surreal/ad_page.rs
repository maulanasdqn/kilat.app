use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use super::ad_group_query::{build_card_where, AD_FACTS, LIVE_COUNT, PRODUCT_KEYS, SHOP_LINK};
use super::brand_query::load_ad_owner;
use super::text_where::build_text_where;
use super::{SurrealStore, ROW_FIELDS};
use crate::domain::ad_list::{AdFilter, AdMedia, AdSort};
use crate::domain::brand_mix::{sort_by_brand_turn, MIX_WINDOW};
use crate::domain::list_page::{ItemPage, ListFilter};
use crate::domain::marketing::Ad;
use crate::domain::port::Result;

const AD_TEXTS: [&str; 1] = ["search_text"];
const AD_MATCH: &str = "(!$countries OR countries CONTAINSANY $countries) \
    AND (!$product OR version_key IN $product_keys) \
    AND ($media = 'all' OR ($media = 'video' AND video_url) OR ($media = 'image' AND !video_url))";
const MAX_VERSIONS: usize = 100;

fn get_ad_order(sort: AdSort) -> &'static str {
    match sort {
        AdSort::Recent => "empty_order, newest_at DESC",
        AdSort::Running => "empty_order, run_days DESC, newest_at DESC",
        AdSort::Newest => "empty_order, start_order DESC, newest_at DESC",
    }
}

fn get_media_name(media: AdMedia) -> &'static str {
    match media {
        AdMedia::All => "all",
        AdMedia::Video => "video",
        AdMedia::Image => "image",
    }
}

fn build_vars(tenant_id: Uuid, list: &ListFilter) -> Value {
    json!({
        "tenant_id": tenant_id,
        "source": list.source,
        "words": list.get_search_words(),
        "search_key": list.get_search_key(),
        "search_type": list.find_search_type(),
        "limit": list.per_page,
        "offset": list.offset(),
    })
}

#[derive(Deserialize)]
struct CardOrder {
    total: i64,
    rows: Vec<CardKey>,
}

#[derive(Deserialize)]
struct CardKey {
    version_key: String,
    brand_key: String,
}

fn build_filter_vars(tenant_id: Uuid, filter: &AdFilter, owner: Value) -> Value {
    let mut vars = build_vars(tenant_id, &filter.list);
    vars["owner"] = owner;
    vars["min_days"] = json!(filter.min_days);
    vars["countries"] = json!(filter.countries);
    vars["fit"] = json!(filter.fit);
    vars["product"] = json!(filter.product);
    vars["shop_domains"] = json!(filter.shop_domains);
    vars["media"] = json!(get_media_name(filter.media));
    vars
}

fn build_items_query(page_source: &str, filter: &AdFilter) -> String {
    let text_where = build_text_where(&AD_TEXTS, &filter.list);
    format!(
        "LET $product_keys = ({PRODUCT_KEYS}); \
         LET $page = (SELECT * OMIT search_text, landing_text FROM {page_source}); \
         LET $leads = (SELECT *, {LIVE_COUNT}, (SELECT id, started_at ?? created_at AS age_order, \
             IF {AD_MATCH}{text_where} THEN 0 ELSE 1 END AS match_order \
             FROM $parent.versions ORDER BY match_order, age_order, id LIMIT 1)[0].id AS lead FROM $page); \
         RETURN (SELECT VALUE object::extend( \
             (SELECT {ROW_FIELDS}, {SHOP_LINK} FROM $parent.lead)[0], {AD_FACTS}) FROM $leads);"
    )
}

pub async fn load_ad_page(
    store: &SurrealStore,
    tenant_id: Uuid,
    filter: &AdFilter,
) -> Result<ItemPage<Ad>> {
    let owner = json!(load_ad_owner(store, tenant_id, filter).await?);
    let vars = build_filter_vars(tenant_id, filter, owner);
    let offset = usize::try_from(filter.list.offset()).unwrap_or(usize::MAX);
    if offset < MIX_WINDOW {
        return load_mixed_page(store, filter, vars).await;
    }
    let card_where = build_card_where(filter);
    let order = get_ad_order(filter.sort);
    let total_query = format!(
        "LET $product_keys = ({PRODUCT_KEYS}); \
         RETURN (SELECT count() FROM ad_cards WHERE {card_where} GROUP ALL)[0].count ?? 0;"
    );
    let total: Option<i64> = store.find_row(&total_query, vars.clone()).await?;
    let source = format!("ad_cards WHERE {card_where} ORDER BY {order} LIMIT $limit START $offset");
    let items = store
        .load_rows(&build_items_query(&source, filter), vars)
        .await?;
    Ok(ItemPage {
        items,
        total: total.unwrap_or_default(),
    })
}

async fn load_mixed_page(
    store: &SurrealStore,
    filter: &AdFilter,
    vars: Value,
) -> Result<ItemPage<Ad>> {
    let card_where = build_card_where(filter);
    let order = get_ad_order(filter.sort);
    let reach = (filter.list.offset() + filter.list.per_page).max(MIX_WINDOW as i64);
    let mut order_vars = vars.clone();
    order_vars["reach"] = json!(reach);
    let order_query = format!(
        "LET $product_keys = ({PRODUCT_KEYS}); \
         RETURN {{ total: (SELECT count() FROM ad_cards WHERE {card_where} GROUP ALL)[0].count ?? 0, \
             rows: (SELECT version_key, brand_key FROM ad_cards WHERE {card_where} \
                 ORDER BY {order} LIMIT $reach) }};"
    );
    let Some(found) = store
        .find_row::<CardOrder>(&order_query, order_vars)
        .await?
    else {
        return Ok(ItemPage {
            items: Vec::new(),
            total: 0,
        });
    };
    let keys = list_page_keys(found.rows, &filter.list);
    let mut page_vars = vars;
    page_vars["keys"] = json!(keys);
    let source = "$keys.map(|$key| type::record('ad_cards', [$tenant_id, $key]))";
    let items = store
        .load_rows(&build_items_query(source, filter), page_vars)
        .await?;
    Ok(ItemPage {
        items,
        total: found.total,
    })
}

fn list_page_keys(rows: Vec<CardKey>, list: &ListFilter) -> Vec<String> {
    let brand_of = |row: &CardKey| match row.brand_key.as_str() {
        "" => row.version_key.clone(),
        brand => brand.to_string(),
    };
    let skip = usize::try_from(list.offset()).unwrap_or(usize::MAX);
    let take = usize::try_from(list.per_page).unwrap_or_default();
    let mixed = sort_by_brand_turn(rows, brand_of)
        .into_iter()
        .skip(skip)
        .take(take);
    mixed.map(|row| row.version_key).collect()
}

pub async fn find_ad_row(store: &SurrealStore, tenant_id: Uuid, id: Uuid) -> Result<Option<Ad>> {
    Ok(load_ad_rows(store, tenant_id, &[id]).await?.pop())
}

pub async fn load_ad_rows(store: &SurrealStore, tenant_id: Uuid, ids: &[Uuid]) -> Result<Vec<Ad>> {
    let query = format!(
        "LET $rows = (SELECT {ROW_FIELDS}, {SHOP_LINK} \
             FROM $ids.map(|$id| type::record('ads', <uuid>$id)) WHERE tenant_id = $tenant_id); \
         LET $keys = $rows.map(|$row| $row.version_key); \
         LET $cards = (SELECT * OMIT search_text, landing_text \
             FROM $keys.map(|$key| type::record('ad_cards', [$tenant_id, $key]))); \
         LET $facts = (SELECT version_key, {AD_FACTS} AS facts \
             FROM (SELECT *, {LIVE_COUNT} FROM $cards)); \
         $rows.map(|$row| object::extend($row, \
             $facts[WHERE version_key = $row.version_key][0].facts));"
    );
    let vars = json!({ "ids": ids, "tenant_id": tenant_id });
    store.load_rows(&query, vars).await
}

pub async fn load_versions(store: &SurrealStore, tenant_id: Uuid, id: Uuid) -> Result<Vec<Ad>> {
    let query = format!(
        "LET $key = (SELECT VALUE version_key FROM type::record('ads', <uuid>$id) \
             WHERE tenant_id = $tenant_id)[0]; \
         SELECT {ROW_FIELDS}, started_at ?? created_at AS age_order, \
             last_seen_at ?? created_at AS last_seen_at, \
             duration::days(time::now() - (last_seen_at ?? created_at)) AS days_since_seen \
         FROM ads WHERE tenant_id = $tenant_id AND version_key = $key AND $key \
         ORDER BY age_order LIMIT {MAX_VERSIONS}"
    );
    let vars = json!({ "id": id, "tenant_id": tenant_id });
    store.load_rows(&query, vars).await
}
