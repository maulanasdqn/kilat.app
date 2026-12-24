use std::cmp::Reverse;
use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use super::shop_stats::{build_product_change, clean_domain, load_first_counts, NamedCount};
use super::SurrealStore;
use crate::domain::port::Result;
use crate::domain::shop_list::ShopSort;

const LAUNCH_TOTALS: &str = "SELECT shop_id AS name, count() AS total FROM products \
    WHERE tenant_id = $tenant_id AND shop_id AND launched_at > time::now() - 30d GROUP BY name";
const AD_TOTALS: &str = "SELECT landing_domain AS name, count() AS total FROM ads \
    WHERE tenant_id = $tenant_id AND landing_domain GROUP BY name";

#[derive(Debug, Deserialize)]
pub struct ShopKey {
    id: Uuid,
    domain: String,
    product_count: Option<i64>,
    opened_at: Option<DateTime<Utc>>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy)]
pub struct ShopOrder {
    pub catalog_id: Uuid,
    pub sort: ShopSort,
}

type Scores = HashMap<Uuid, i64>;

async fn load_totals(
    store: &SurrealStore,
    query: &str,
    catalog_id: Uuid,
) -> Result<HashMap<String, i64>> {
    let vars = json!({ "tenant_id": catalog_id });
    let rows: Vec<NamedCount> = store.load_rows(query, vars).await?;
    Ok(rows.into_iter().map(|row| (row.name, row.total)).collect())
}

fn build_scores(keys: &[ShopKey], score: impl Fn(&ShopKey) -> Option<i64>) -> Scores {
    keys.iter()
        .filter_map(|key| score(key).map(|value| (key.id, value)))
        .collect()
}

async fn load_scores(store: &SurrealStore, keys: &[ShopKey], order: ShopOrder) -> Result<Scores> {
    let scores = match order.sort {
        ShopSort::Recent => Scores::new(),
        ShopSort::Products => build_scores(keys, |key| key.product_count),
        ShopSort::Newest => build_scores(keys, |key| key.opened_at.map(|time| time.timestamp())),
        ShopSort::Launches => {
            let totals = load_totals(store, LAUNCH_TOTALS, order.catalog_id).await?;
            build_scores(keys, |key| totals.get(&key.id.to_string()).copied())
        }
        ShopSort::Ads => {
            let totals = load_totals(store, AD_TOTALS, order.catalog_id).await?;
            build_scores(keys, |key| totals.get(&clean_domain(&key.domain)).copied())
        }
        ShopSort::Growth => {
            let firsts = load_first_counts(store, None).await?;
            build_scores(keys, |key| {
                build_product_change(firsts.get(&key.id)?, key.product_count, key.updated_at)
            })
        }
    };
    Ok(scores)
}

pub async fn sort_shop_keys(
    store: &SurrealStore,
    mut keys: Vec<ShopKey>,
    order: ShopOrder,
) -> Result<Vec<Uuid>> {
    let scores = load_scores(store, &keys, order).await?;
    keys.sort_by_key(|key| {
        let value = scores.get(&key.id).copied();
        (Reverse(value), Reverse(key.updated_at), key.id)
    });
    Ok(keys.into_iter().map(|key| key.id).collect())
}
