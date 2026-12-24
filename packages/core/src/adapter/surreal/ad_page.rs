use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use super::ad_group_query::{build_groups, build_key_groups, AD_FACTS, AD_MATCH, SHOP_LINK};
use super::brand_query::load_ad_owner;
use super::text_where::build_text_where;
use super::{SurrealStore, ROW_FIELDS};
use crate::domain::ad_list::{AdFilter, AdMedia, AdSort};
use crate::domain::list_page::{ItemPage, ListFilter};
use crate::domain::marketing::Ad;
use crate::domain::port::Result;

const AD_TEXTS: [&str; 4] = ["title", "brand", "body", "landing_domain"];
const MAX_VERSIONS: usize = 100;

#[derive(Deserialize)]
struct AdRows {
    total: i64,
    items: Vec<Ad>,
}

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
        "limit": list.per_page,
        "offset": list.offset(),
    })
}

fn build_ad_where(list: &ListFilter) -> String {
    let text_where = build_text_where(&AD_TEXTS, list);
    if text_where.is_empty() {
        return text_where;
    }
    format!(" AND ($search_key IN (found_words ?? []) OR (true{text_where}))")
}

pub async fn load_ad_page(
    store: &SurrealStore,
    tenant_id: Uuid,
    filter: &AdFilter,
) -> Result<ItemPage<Ad>> {
    let mut vars = build_vars(tenant_id, &filter.list);
    vars["owner"] = json!(load_ad_owner(store, tenant_id, filter).await?);
    vars["min_days"] = json!(filter.min_days);
    vars["countries"] = json!(filter.countries);
    vars["fit"] = json!(filter.fit);
    vars["product"] = json!(filter.product);
    vars["shop_domains"] = json!(filter.shop_domains);
    vars["media"] = json!(get_media_name(filter.media));
    let text_where = build_ad_where(&filter.list);
    let is_match = format!("{AD_MATCH}{text_where}");
    let query = format!(
        "LET $groups = {groups}; \
         LET $page = (SELECT * FROM $groups ORDER BY {order} LIMIT $limit START $offset); \
         LET $leads = (SELECT *, (SELECT id, started_at ?? created_at AS age_order \
             FROM ads WHERE tenant_id = $tenant_id AND version_key = $parent.version_key \
                 AND {is_match} ORDER BY age_order, id LIMIT 1)[0].id AS lead FROM $page); \
         LET $items = (SELECT VALUE object::extend( \
             (SELECT {ROW_FIELDS}, {SHOP_LINK} FROM $parent.lead)[0], {AD_FACTS}) FROM $leads); \
         RETURN {{ total: count($groups), items: $items }};",
        groups = build_groups(&is_match),
        order = get_ad_order(filter.sort),
    );
    let found: Option<AdRows> = store.find_row(&query, vars).await?;
    Ok(found.map_or_else(
        || ItemPage {
            items: Vec::new(),
            total: 0,
        },
        |rows| ItemPage {
            items: rows.items,
            total: rows.total,
        },
    ))
}

pub async fn find_ad_row(store: &SurrealStore, tenant_id: Uuid, id: Uuid) -> Result<Option<Ad>> {
    Ok(load_ad_rows(store, tenant_id, &[id]).await?.pop())
}

pub async fn load_ad_rows(store: &SurrealStore, tenant_id: Uuid, ids: &[Uuid]) -> Result<Vec<Ad>> {
    let query = format!(
        "LET $rows = (SELECT {ROW_FIELDS}, {SHOP_LINK} \
             FROM $ids.map(|$id| type::record('ads', <uuid>$id)) WHERE tenant_id = $tenant_id); \
         LET $keys = $rows.map(|$row| $row.version_key); \
         LET $facts = (SELECT version_key, {AD_FACTS} AS facts FROM {groups}); \
         $rows.map(|$row| object::extend($row, \
             $facts[WHERE version_key = $row.version_key][0].facts));",
        groups = build_key_groups(),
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
