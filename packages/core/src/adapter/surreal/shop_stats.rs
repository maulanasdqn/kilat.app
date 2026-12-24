use std::collections::HashMap;

use chrono::{DateTime, Duration, Utc};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use super::{SurrealStore, GIFT_WHERE};
use crate::domain::port::Result;
use crate::domain::shop::Shop;
use crate::domain::shop_list::{ProductCard, ShopSummary};

const READ_LIMIT: i64 = 250;
const TOP_PRODUCT_LIMIT: u32 = 4;
const PRODUCT_TOTALS: &str = "SELECT shop_id, count() AS read_count, \
        math::sum(IF launched_at > time::now() - 30d THEN 1 ELSE 0 END) AS launch_count, \
        math::sum(IF sales_rank THEN 1 ELSE 0 END) AS ranked_count \
    FROM products WHERE shop_id IN $ids GROUP BY shop_id";
const AD_TOTALS: &str = "SELECT landing_domain AS name, count() AS total FROM ads \
    WHERE tenant_id = $tenant_id AND landing_domain IN $domains GROUP BY name";
const FIRST_COUNTS: &str = "SELECT shop_id, array::first(array::group(product_count)) AS total, \
        time::min(captured_at) AS captured_at \
    FROM (SELECT shop_id, product_count, captured_at FROM shop_snapshots \
        WHERE ($ids IS NULL OR shop_id IN $ids) AND product_count >= 0 \
        AND captured_at > time::now() - 30d ORDER BY captured_at) GROUP BY shop_id";

#[derive(Debug, Deserialize)]
pub struct NamedCount {
    pub name: String,
    pub total: i64,
}

#[derive(Debug, Deserialize)]
pub struct FirstCount {
    shop_id: Uuid,
    total: i64,
    captured_at: DateTime<Utc>,
}

#[derive(Debug, Default, Clone, Deserialize)]
struct ProductTotals {
    #[serde(default)]
    shop_id: Uuid,
    read_count: i64,
    launch_count: i64,
    ranked_count: i64,
}

#[derive(Debug, Deserialize)]
struct TopProduct {
    shop_id: Uuid,
    #[serde(flatten)]
    card: ProductCard,
}

pub fn clean_domain(domain: &str) -> String {
    domain.replace("www.", "")
}

pub fn build_product_change(
    first: &FirstCount,
    product_count: Option<i64>,
    updated_at: DateTime<Utc>,
) -> Option<i64> {
    let is_older = first.captured_at < updated_at - Duration::days(1);
    product_count
        .filter(|count| is_older && *count >= 0)
        .map(|count| count - first.total)
}

pub async fn load_first_counts(
    store: &SurrealStore,
    ids: Option<&[Uuid]>,
) -> Result<HashMap<Uuid, FirstCount>> {
    let rows: Vec<FirstCount> = store.load_rows(FIRST_COUNTS, json!({ "ids": ids })).await?;
    Ok(rows.into_iter().map(|row| (row.shop_id, row)).collect())
}

async fn load_top_products(store: &SurrealStore, ids: &[Uuid]) -> Result<Vec<TopProduct>> {
    let reads: Vec<String> = (0..ids.len())
        .map(|index| {
            format!(
                "(SELECT record::id(id) AS id, shop_id, title, price, currency, image_url, \
                 image_key, source_url, sales_rank, launched_at, \
                 sales_rank ?? 1000000 AS rank_order FROM products \
                 WHERE shop_id = $ids[{index}] AND !{GIFT_WHERE} \
                 ORDER BY rank_order, launched_at DESC LIMIT {TOP_PRODUCT_LIMIT})"
            )
        })
        .collect();
    let query = format!("RETURN array::flatten([{}])", reads.join(", "));
    store.load_rows(&query, json!({ "ids": ids })).await
}

async fn load_ad_totals(store: &SurrealStore, shops: &[Shop]) -> Result<HashMap<String, i64>> {
    let domains: Vec<String> = shops
        .iter()
        .map(|shop| clean_domain(&shop.details.domain))
        .collect();
    let tenant_id = shops.first().map(|shop| shop.tenant_id);
    let vars = json!({ "tenant_id": tenant_id, "domains": domains });
    let rows: Vec<NamedCount> = store.load_rows(AD_TOTALS, vars).await?;
    Ok(rows.into_iter().map(|row| (row.name, row.total)).collect())
}

fn build_age(shop: &Shop, read_count: i64) -> Option<i64> {
    let opened_at = shop.details.opened_at.filter(|_| read_count < READ_LIMIT)?;
    Some((Utc::now() - opened_at).num_days())
}

pub async fn load_shop_stats(store: &SurrealStore, shops: Vec<Shop>) -> Result<Vec<ShopSummary>> {
    if shops.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<Uuid> = shops.iter().map(|shop| shop.id).collect();
    let totals: Vec<ProductTotals> = store
        .load_rows(PRODUCT_TOTALS, json!({ "ids": ids }))
        .await?;
    let ad_totals = load_ad_totals(store, &shops).await?;
    let firsts = load_first_counts(store, Some(&ids)).await?;
    let tops = load_top_products(store, &ids).await?;
    let build = |shop: Shop| {
        let found = totals.iter().find(|row| row.shop_id == shop.id);
        let counts = found.cloned().unwrap_or_default();
        let cards = tops.iter().filter(|row| row.shop_id == shop.id);
        ShopSummary {
            launch_count: counts.launch_count,
            ranked_count: counts.ranked_count,
            product_change: firsts.get(&shop.id).and_then(|first| {
                build_product_change(first, shop.details.product_count, shop.updated_at)
            }),
            ad_count: ad_totals.get(&clean_domain(&shop.details.domain)).copied(),
            age_days: build_age(&shop, counts.read_count),
            top_products: cards.map(|row| row.card.clone()).collect(),
            shop,
        }
    };
    Ok(shops.into_iter().map(build).collect())
}
