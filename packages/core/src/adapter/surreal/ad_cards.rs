use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use super::SurrealStore;
use crate::domain::port::Result;

const BATCH_KEYS: usize = 500;
const VERSION_FACTS: &str = "tenant_id, version_key, count() AS version_count, \
    array::group(id) AS versions, array::group(source)[0] AS source, array::group(brand)[0] AS brand, \
    array::group(landing_domain)[0] AS landing_domain, \
    time::min(started_at) AS started_at, time::min(created_at) AS found_at, \
    time::max(created_at) AS newest_at, time::max(last_seen_at ?? created_at) AS last_seen_at, \
    time::max(checked_at) AS checked_at, array::group(countries) AS countries, \
    array::group(IF video_url THEN countries ELSE [] END) AS video_countries, \
    array::group(IF video_url THEN [] ELSE countries END) AS image_countries, \
    math::max(IF video_url THEN 1 ELSE 0 END) = 1 AS has_video, \
    math::max(IF video_url THEN 0 ELSE 1 END) = 1 AS has_image, \
    math::min(IF image_url OR video_url OR body THEN 0 ELSE 1 END) AS empty_order, \
    array::group(product_types ?? []) AS product_types, \
    array::group(found_words ?? []) AS found_words, \
    array::group(search_text ?? '') AS search_texts, \
    array::group(landing_url ?? '') AS landing_urls";
const CARD_FIELDS: &str = "tenant_id, version_key, version_count, versions, source, brand, \
    landing_domain, started_at, found_at, newest_at, last_seen_at, checked_at, countries, \
    video_countries, image_countries, has_video, has_image, empty_order, product_types, \
    found_words, started_at ?? found_at AS start_order, \
    IF last_seen_at > (started_at ?? found_at) \
        THEN duration::days(last_seen_at - (started_at ?? found_at)) ELSE 0 END AS run_days, \
    string::lowercase(string::trim(brand ?? '')) AS brand_key, \
    array::join(search_texts, '\\n') AS search_text, \
    string::lowercase(array::join(landing_urls, '\\n')) AS landing_text";
const STALE_CARDS: &str = "SELECT tenant_id, version_key FROM ( \
        SELECT tenant_id, version_key, version_count, checked_at, \
            type::record('ad_cards', [tenant_id, version_key]).{ version_count, checked_at } \
                AS card \
        FROM (SELECT tenant_id, version_key, count() AS version_count, \
            time::max(checked_at) AS checked_at FROM ads WHERE version_key \
            GROUP BY tenant_id, version_key)) \
    WHERE card.version_count != version_count OR card.checked_at != checked_at";

#[derive(Deserialize)]
struct CardKey {
    tenant_id: Uuid,
    version_key: String,
}

pub fn build_card_query(key_where: &str) -> String {
    format!(
        "SELECT {CARD_FIELDS} FROM (SELECT {VERSION_FACTS} FROM ads \
            WHERE tenant_id = $tenant_id AND {key_where} GROUP BY tenant_id, version_key)"
    )
}

async fn save_first_cards(store: &SurrealStore) -> Result<()> {
    let query = format!(
        "IF !(SELECT VALUE id FROM ad_cards LIMIT 1) {{ \
             INSERT INTO ad_cards (SELECT [tenant_id, version_key] AS id, {CARD_FIELDS} \
                 FROM (SELECT {VERSION_FACTS} FROM ads WHERE version_key \
                     GROUP BY tenant_id, version_key)) RETURN NONE; }};"
    );
    store.run(&query, json!({})).await
}

async fn save_key_cards(store: &SurrealStore, rows: Vec<CardKey>) -> Result<()> {
    let mut tenants: BTreeMap<Uuid, Vec<String>> = BTreeMap::new();
    for row in rows {
        tenants
            .entry(row.tenant_id)
            .or_default()
            .push(row.version_key);
    }
    let query = format!(
        "LET $cards = ({}); FOR $card IN $cards {{ \
             UPSERT type::record('ad_cards', [$card.tenant_id, $card.version_key]) \
                 CONTENT $card RETURN NONE; }};",
        build_card_query("version_key IN $keys")
    );
    for (tenant_id, keys) in tenants {
        for part in keys.chunks(BATCH_KEYS) {
            let vars = json!({ "tenant_id": tenant_id, "keys": part });
            store.run(&query, vars).await?;
        }
    }
    Ok(())
}

pub async fn delete_all_cards(store: &SurrealStore) -> Result<()> {
    store.run("DELETE ad_cards RETURN NONE", json!({})).await
}

pub async fn save_stale_cards(store: &SurrealStore) -> Result<usize> {
    save_first_cards(store).await?;
    let stale: Vec<CardKey> = store.load_rows(STALE_CARDS, json!({})).await?;
    let count = stale.len();
    save_key_cards(store, stale).await?;
    Ok(count)
}
