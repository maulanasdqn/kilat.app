use serde_json::json;
use uuid::Uuid;

use super::shop_stats::format_domain;
use super::SurrealStore;
use crate::domain::ad_list::{AdFilter, Advertiser, AdvertiserFilter, AdvertiserSort};
use crate::domain::brand_index::{BrandIndex, BrandShop};
use crate::domain::brand_owner::AdOwner;
use crate::domain::list_page::ItemPage;
use crate::domain::port::Result;

const AD_GROUPS: &str = "SELECT *, IF running_order >= 0 THEN running_order END AS longest_days \
    FROM (SELECT brand, landing_domain, count() AS ad_count, \
        math::sum(video_order) AS video_count, time::min(started_at) AS first_started_at, \
        math::max(IF started_at THEN duration::days(last_seen_at - started_at) ELSE -1 END) \
            AS running_order, \
        time::max(last_seen_at) AS last_seen_at \
    FROM (SELECT brand, landing_domain, version_key, time::min(started_at) AS started_at, \
        math::max(IF video_url THEN 1 ELSE 0 END) AS video_order, \
        time::max(last_seen_at ?? created_at) AS last_seen_at \
    FROM ads WHERE tenant_id = $tenant_id \
        AND (!$countries OR countries CONTAINSANY $countries) GROUP BY brand, landing_domain, version_key) \
    GROUP BY brand, landing_domain)";
const BRAND_SHOPS: &str =
    "SELECT record::id(id) AS id, domain, name FROM shops WHERE tenant_id = $tenant_id";

pub async fn load_brand_index(store: &SurrealStore, tenant_id: Uuid) -> Result<BrandIndex> {
    load_country_index(store, tenant_id, &[]).await
}

async fn load_country_index(
    store: &SurrealStore,
    tenant_id: Uuid,
    countries: &[String],
) -> Result<BrandIndex> {
    let vars = json!({ "tenant_id": tenant_id, "countries": countries });
    let groups = store.load_rows(AD_GROUPS, vars.clone()).await?;
    let mut shops: Vec<BrandShop> = store.load_rows(BRAND_SHOPS, vars).await?;
    for shop in &mut shops {
        shop.domain = format_domain(&shop.domain);
    }
    Ok(BrandIndex::new(groups, shops))
}

pub async fn load_ad_owner(
    store: &SurrealStore,
    tenant_id: Uuid,
    filter: &AdFilter,
) -> Result<Option<AdOwner>> {
    if filter.brand.is_none() && filter.domain.is_none() {
        return Ok(None);
    }
    let index = load_brand_index(store, tenant_id).await?;
    let by_domain = filter
        .domain
        .as_deref()
        .map(|domain| index.find_domain_owner(domain));
    let by_brand = filter
        .brand
        .as_deref()
        .map(|brand| index.find_brand_owner(brand));
    Ok(by_domain.or(by_brand))
}

pub async fn load_advertiser_page(
    store: &SurrealStore,
    tenant_id: Uuid,
    filter: &AdvertiserFilter,
) -> Result<ItemPage<Advertiser>> {
    let index = load_country_index(store, tenant_id, &filter.countries).await?;
    let mut rows = index.build_advertisers();
    rows.retain(|row| filter.is_row_match(row));
    sort_advertisers(&mut rows, filter.sort);
    let total = i64::try_from(rows.len()).unwrap_or(i64::MAX);
    let skip = usize::try_from(filter.list.offset()).unwrap_or(0);
    let take = usize::try_from(filter.list.per_page).unwrap_or(0);
    let items = rows.into_iter().skip(skip).take(take).collect();
    Ok(ItemPage { items, total })
}

fn sort_advertisers(rows: &mut [Advertiser], sort: AdvertiserSort) {
    use std::cmp::Reverse;
    match sort {
        AdvertiserSort::Ads => {
            rows.sort_by_key(|row| (Reverse(row.ad_count), Reverse(row.last_seen_at)));
        }
        AdvertiserSort::Running => {
            rows.sort_by_key(|row| (Reverse(row.longest_days), Reverse(row.ad_count)));
        }
        AdvertiserSort::Recent => rows.sort_by_key(|row| Reverse(row.last_seen_at)),
    }
}
