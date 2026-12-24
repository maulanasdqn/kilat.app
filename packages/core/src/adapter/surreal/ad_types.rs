use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use super::ad_cards::save_key_cards;
use super::{SurrealStore, ROW_FIELDS};
use crate::domain::ad_fit::find_ad_types;
use crate::domain::marketing::AdDraft;
use crate::domain::port::Result;
use crate::domain::product_type::TYPES_VERSION;

const BATCH_ROWS: usize = 500;
const LIST_TYPES: &str = "SELECT VALUE name FROM ( \
    SELECT product_types AS name, count() AS ad_count FROM ( \
        SELECT product_types FROM ads WHERE tenant_id = $tenant_id \
            AND product_types AND (!$countries OR countries CONTAINSANY $countries) \
        SPLIT product_types) GROUP BY name ORDER BY ad_count DESC, name)";
const SAVE_TYPES: &str = "FOR $row IN $rows { UPDATE type::record('ads', <uuid>$row.id) SET \
    product_types = $row.types, types_version = $types_version RETURN NONE; }; \
    LET $all = $rows.map(|$row| type::record('ads', <uuid>$row.id).{ tenant_id, version_key }); \
    RETURN $all;";

#[derive(Deserialize)]
struct UntypedAd {
    id: Uuid,
    #[serde(flatten)]
    details: AdDraft,
}

pub async fn load_ad_types(
    store: &SurrealStore,
    tenant_id: Uuid,
    countries: &[String],
) -> Result<Vec<String>> {
    let vars = json!({ "tenant_id": tenant_id, "countries": countries });
    store.load_rows(LIST_TYPES, vars).await
}

pub async fn save_missing_types(store: &SurrealStore) -> Result<usize> {
    let query = format!(
        "SELECT {ROW_FIELDS} FROM ads WHERE types_version IS NONE \
         OR types_version < $types_version LIMIT {BATCH_ROWS}"
    );
    let mut saved = 0;
    loop {
        let vars = json!({ "types_version": TYPES_VERSION });
        let ads: Vec<UntypedAd> = store.load_rows(&query, vars).await?;
        let rows: Vec<_> = ads
            .iter()
            .map(|ad| json!({ "id": ad.id, "types": find_ad_types(&ad.details) }))
            .collect();
        let vars = json!({ "rows": rows, "types_version": TYPES_VERSION });
        let changed = store.load_rows(SAVE_TYPES, vars).await?;
        save_key_cards(store, changed).await?;
        saved += ads.len();
        if ads.len() < BATCH_ROWS {
            return Ok(saved);
        }
    }
}
