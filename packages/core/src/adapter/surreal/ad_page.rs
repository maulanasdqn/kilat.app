use serde_json::{json, Value};
use uuid::Uuid;

use super::{SurrealStore, ROW_FIELDS};
use crate::domain::ad_list::{
    AdFilter, AdMedia, AdSort, Advertiser, AdvertiserFilter, AdvertiserSort,
};
use crate::domain::list_page::{ItemPage, ListFilter};
use crate::domain::marketing::Ad;
use crate::domain::port::Result;

const SHOP_LINK: &str = "(SELECT VALUE <string>record::id(id) FROM shops \
    WHERE tenant_id = $tenant_id AND string::replace(domain, 'www.', '') = $parent.landing_domain \
    LIMIT 1)[0] AS shop_id";
const AD_WHERE: &str = "tenant_id = $tenant_id AND (!$source OR source = $source) \
    AND (!$domain OR landing_domain = $domain) \
    AND ($shop_domains IS NULL OR landing_domain IN $shop_domains) \
    AND ($media = 'all' OR ($media = 'video' AND video_url) OR ($media = 'image' AND !video_url)) \
    AND (!$search OR string::contains(string::lowercase(title), $search) \
        OR string::contains(string::lowercase(brand ?? ''), $search) \
        OR string::contains(string::lowercase(body ?? ''), $search))";
const AD_EXTRA: &str =
    "IF started_at THEN duration::days(time::now() - started_at) END AS days_running, \
    started_at ?? d'2999-01-01T00:00:00Z' AS running_order, \
    started_at ?? d'1970-01-01T00:00:00Z' AS newest_order";
const ADVERTISER_WHERE: &str = "tenant_id = $tenant_id AND brand \
    AND (!$search OR string::contains(string::lowercase(brand), $search))";
const ADVERTISER_GROUP: &str = "SELECT brand, count() AS ad_count, \
    math::sum(IF video_url THEN 1 ELSE 0 END) AS video_count, \
    time::min(started_at) AS first_started_at, \
    array::first(array::group(landing_domain)) AS landing_domain, \
    time::max(created_at) AS last_seen_at FROM ads";

fn get_ad_order(sort: AdSort) -> &'static str {
    match sort {
        AdSort::Recent => "created_at DESC",
        AdSort::Running => "running_order, created_at DESC",
        AdSort::Newest => "newest_order DESC, created_at DESC",
    }
}

fn get_advertiser_order(sort: AdvertiserSort) -> &'static str {
    match sort {
        AdvertiserSort::Ads => "ad_count DESC, last_seen_at DESC",
        AdvertiserSort::Running => "running_order, ad_count DESC",
        AdvertiserSort::Recent => "last_seen_at DESC",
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
        "search": list.search.as_deref().map(str::to_lowercase),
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
    vars["domain"] = json!(filter.domain);
    vars["shop_domains"] = json!(filter.shop_domains);
    vars["media"] = json!(get_media_name(filter.media));
    let count_query = format!("RETURN count(SELECT id FROM ads WHERE {AD_WHERE})");
    let total = store.load_count(&count_query, vars.clone()).await?;
    let rows_query = format!(
        "SELECT {ROW_FIELDS}, {AD_EXTRA}, {SHOP_LINK} FROM ads WHERE {AD_WHERE} \
         ORDER BY {} LIMIT $limit START $offset",
        get_ad_order(filter.sort)
    );
    let items = store.load_rows(&rows_query, vars).await?;
    Ok(ItemPage { items, total })
}

pub async fn load_advertiser_page(
    store: &SurrealStore,
    tenant_id: Uuid,
    filter: &AdvertiserFilter,
) -> Result<ItemPage<Advertiser>> {
    let vars = build_vars(tenant_id, &filter.list);
    let count_query =
        format!("RETURN count(SELECT brand FROM ads WHERE {ADVERTISER_WHERE} GROUP BY brand)");
    let total = store.load_count(&count_query, vars.clone()).await?;
    let rows_query = format!(
        "SELECT *, {SHOP_LINK}, \
            IF first_started_at THEN duration::days(time::now() - first_started_at) END AS longest_days, \
            first_started_at ?? d'2999-01-01T00:00:00Z' AS running_order \
         FROM ({ADVERTISER_GROUP} WHERE {ADVERTISER_WHERE} GROUP BY brand) \
         ORDER BY {} LIMIT $limit START $offset",
        get_advertiser_order(filter.sort)
    );
    let items = store.load_rows(&rows_query, vars).await?;
    Ok(ItemPage { items, total })
}
