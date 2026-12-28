use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::json;

use crate::adapter::surreal::ad_group_query::OWNER_WHERE;
use crate::adapter::surreal::brand_query::load_brand_index;
use crate::adapter::surreal::price_drop::GIFT_WHERE;
use crate::adapter::surreal::SurrealStore;
use crate::domain::port::Result;
use crate::domain::shop::Shop;
use crate::domain::shop_facts::count_recent_ads;
use crate::domain::shop_figures::{
    build_ad_weeks, build_launch_weeks, count_ad_countries, AdSpan, PriceSpread, ShopFigures,
};

const FIGURE_DAYS: &str = "84d";

#[derive(Debug, Clone, Copy, Deserialize)]
struct PriceRow {
    lowest: Option<f64>,
    highest: Option<f64>,
    average: Option<f64>,
    priced_count: i64,
}

fn build_ad_query() -> String {
    format!(
        "SELECT start_order, last_seen_at, countries ?? [] AS countries FROM ad_cards \
         WHERE tenant_id = $tenant_id AND {OWNER_WHERE} \
         AND last_seen_at > time::now() - {FIGURE_DAYS}"
    )
}

fn build_price_query() -> String {
    format!(
        "SELECT math::min(price) AS lowest, math::max(price) AS highest, \
             math::mean(price) AS average, count() AS priced_count \
         FROM products WHERE shop_id = $shop_id AND price > 0 AND !{GIFT_WHERE} GROUP ALL"
    )
}

fn build_price_spread(row: PriceRow) -> Option<PriceSpread> {
    let round = |value: f64| value.round() as i64;
    Some(PriceSpread {
        lowest: round(row.lowest?),
        highest: round(row.highest?),
        average: round(row.average?),
        priced_count: row.priced_count,
    })
    .filter(|spread| spread.priced_count > 0)
}

fn build_since_query() -> String {
    format!(
        "SELECT VALUE found_at FROM ad_cards WHERE tenant_id = $tenant_id AND {OWNER_WHERE} \
         ORDER BY found_at LIMIT 1"
    )
}

async fn load_ad_facts(
    store: &SurrealStore,
    shop: &Shop,
) -> Result<(Vec<AdSpan>, Option<DateTime<Utc>>)> {
    let index = load_brand_index(store, shop.tenant_id).await?;
    let owner = index.find_brand_owner(&shop.details.name);
    let vars = json!({ "tenant_id": shop.tenant_id, "owner": owner });
    let since: Vec<DateTime<Utc>> = store.load_rows(&build_since_query(), vars.clone()).await?;
    let spans = store.load_rows(&build_ad_query(), vars).await?;
    Ok((spans, since.into_iter().next()))
}

async fn load_launches(store: &SurrealStore, shop: &Shop) -> Result<Vec<DateTime<Utc>>> {
    let query = format!(
        "SELECT VALUE launched_at FROM products WHERE shop_id = $shop_id \
         AND launched_at > time::now() - {FIGURE_DAYS}"
    );
    store.load_rows(&query, json!({ "shop_id": shop.id })).await
}

pub async fn load_shop_figures(store: &SurrealStore, shop: &Shop) -> Result<ShopFigures> {
    let now = Utc::now();
    let (spans, ads_since) = load_ad_facts(store, shop).await?;
    let launches = load_launches(store, shop).await?;
    let prices: Vec<PriceRow> = store
        .load_rows(&build_price_query(), json!({ "shop_id": shop.id }))
        .await?;
    Ok(ShopFigures {
        ad_weeks: build_ad_weeks(&spans, (ads_since, now)),
        ads_since,
        launch_weeks: build_launch_weeks(&launches, now),
        prices: prices.into_iter().next().and_then(build_price_spread),
        ad_countries: count_ad_countries(&spans),
        recent_ads: count_recent_ads(&spans, (ads_since, now)),
    })
}
