use serde_json::{json, Value};
use uuid::Uuid;

use super::brand_query::load_ad_owner;
use super::text_where::build_text_where;
use super::{SurrealStore, ROW_FIELDS};
use crate::domain::ad_list::{AdFilter, AdMedia, AdSort};
use crate::domain::list_page::{ItemPage, ListFilter};
use crate::domain::marketing::Ad;
use crate::domain::port::Result;

const SHOP_LINK: &str = "(SELECT VALUE <string>record::id(id) FROM shops \
    WHERE tenant_id = $tenant_id AND string::replace(domain, 'www.', '') = $parent.landing_domain \
    LIMIT 1)[0] AS shop_id";
const AD_WHERE: &str = "tenant_id = $tenant_id AND (!$source OR source = $source) \
    AND (!$owner OR ($owner.domain AND landing_domain = $owner.domain) \
        OR (brand IN $owner.names AND !(landing_domain IN $owner.other_domains))) \
    AND (!$min_days OR (started_at \
        AND duration::days((last_seen_at ?? created_at) - started_at) >= $min_days)) \
    AND (!$product OR (landing_domain = $product.domain AND string::ends_with( \
        string::replace(string::split(string::split(string::lowercase(landing_url) + '?', '?')[0] \
            + '#', '#')[0] + '|', '/|', '|'), $product.path + '|'))) \
    AND ($shop_domains IS NULL OR landing_domain IN $shop_domains) \
    AND ($media = 'all' OR ($media = 'video' AND video_url) OR ($media = 'image' AND !video_url))";
const AD_TEXTS: [&str; 4] = ["title", "brand", "body", "landing_domain"];
const AD_EXTRA: &str = "last_seen_at ?? created_at AS last_seen_at, \
    duration::days(time::now() - (last_seen_at ?? created_at)) AS days_since_seen, \
    IF started_at THEN \
        math::max([0, duration::days((last_seen_at ?? created_at) - started_at)]) \
    END AS days_running, \
    IF started_at THEN duration::days((last_seen_at ?? created_at) - started_at) ELSE -1 END \
        AS running_order, \
    IF image_url OR video_url OR body THEN 0 ELSE 1 END AS empty_order, \
    started_at ?? d'1970-01-01T00:00:00Z' AS newest_order";

fn get_ad_order(sort: AdSort) -> &'static str {
    match sort {
        AdSort::Recent => "empty_order, created_at DESC",
        AdSort::Running => "empty_order, running_order DESC, created_at DESC",
        AdSort::Newest => "empty_order, newest_order DESC, created_at DESC",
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
        "limit": list.per_page,
        "offset": list.offset(),
    })
}

pub async fn load_ad_page(
    store: &SurrealStore,
    tenant_id: Uuid,
    filter: &AdFilter,
) -> Result<ItemPage<Ad>> {
    let mut vars = build_vars(tenant_id, &filter.list);
    vars["owner"] = json!(load_ad_owner(store, tenant_id, filter).await?);
    vars["min_days"] = json!(filter.min_days);
    vars["product"] = json!(filter.product);
    vars["shop_domains"] = json!(filter.shop_domains);
    vars["media"] = json!(get_media_name(filter.media));
    let text_where = build_text_where(&AD_TEXTS, &filter.list);
    let count_query = format!("RETURN count(SELECT id FROM ads WHERE {AD_WHERE}{text_where})");
    let total = store.load_count(&count_query, vars.clone()).await?;
    let rows_query = format!(
        "SELECT {ROW_FIELDS}, {AD_EXTRA}, {SHOP_LINK} FROM ads WHERE {AD_WHERE}{text_where} \
         ORDER BY {} LIMIT $limit START $offset",
        get_ad_order(filter.sort)
    );
    let items = store.load_rows(&rows_query, vars).await?;
    Ok(ItemPage { items, total })
}

pub async fn find_ad_row(store: &SurrealStore, tenant_id: Uuid, id: Uuid) -> Result<Option<Ad>> {
    let query = format!(
        "SELECT {ROW_FIELDS}, {AD_EXTRA}, {SHOP_LINK} \
         FROM type::record('ads', <uuid>$id) WHERE tenant_id = $tenant_id"
    );
    let vars = json!({ "id": id, "tenant_id": tenant_id });
    store.find_row(&query, vars).await
}
