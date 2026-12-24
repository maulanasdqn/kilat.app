use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use super::ad_cards::{delete_all_cards, save_stale_cards};
use super::{SurrealStore, ROW_FIELDS};
use crate::domain::ad_fit::{build_ad_text, find_ad_types};
use crate::domain::marketing::AdDraft;
use crate::domain::port::Result;
use crate::domain::product_type::TYPES_VERSION;
use crate::domain::text_fold::fold_text;

const BATCH_ROWS: usize = 500;
const LIST_TYPES: &str = "SELECT VALUE name FROM ( \
    SELECT product_types AS name, count() AS ad_count FROM ( \
        SELECT product_types FROM ads WHERE tenant_id = $tenant_id \
            AND product_types AND (!$countries OR countries CONTAINSANY $countries) \
        SPLIT product_types) GROUP BY name ORDER BY ad_count DESC, name)";
const SAVE_TYPES: &str = "FOR $row IN $rows { UPDATE type::record('ads', <uuid>$row.id) SET \
    product_types = $row.types, search_text = $row.search_text, \
    found_words = $row.found_words, types_version = $types_version RETURN NONE; };";

#[derive(Deserialize)]
struct UntypedAd {
    id: Uuid,
    landing_domain: Option<String>,
    #[serde(default)]
    found_words: Option<Vec<String>>,
    #[serde(flatten)]
    details: AdDraft,
}

fn build_type_row(ad: &UntypedAd) -> Value {
    let words = ad.found_words.iter().flatten();
    json!({
        "id": ad.id,
        "types": find_ad_types(&ad.details),
        "search_text": build_ad_text(&ad.details, ad.landing_domain.as_deref()),
        "found_words": words.map(|word| fold_text(word)).collect::<Vec<_>>(),
    })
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
        if saved == 0 && !ads.is_empty() {
            delete_all_cards(store).await?;
        }
        let rows: Vec<Value> = ads.iter().map(build_type_row).collect();
        let vars = json!({ "rows": rows, "types_version": TYPES_VERSION });
        store.run(SAVE_TYPES, vars).await?;
        saved += ads.len();
        if ads.len() < BATCH_ROWS {
            break;
        }
    }
    if saved > 0 {
        save_stale_cards(store).await?;
    }
    Ok(saved)
}
