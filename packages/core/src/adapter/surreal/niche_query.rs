use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use super::SurrealStore;
use crate::domain::list_page::ListFilter;
use crate::domain::niche::build_top_niches;
use crate::domain::port::Result;

const NICHES_WITH_ADS: &str = "LET $domains = array::distinct( \
        SELECT VALUE landing_domain FROM ads WHERE tenant_id = $tenant_id AND landing_domain); \
    SELECT VALUE niches FROM shops WHERE tenant_id = $tenant_id AND niches \
        AND string::replace(domain, 'www.', '') IN $domains";
const NICHE_DOMAINS: &str = "SELECT VALUE string::replace(domain, 'www.', '') FROM shops \
    WHERE tenant_id = $tenant_id AND $niche IN niches";
const SHOP_NICHES: &str = "SELECT record::id(id) AS id, niches FROM shops \
    WHERE tenant_id = $tenant_id AND niches";

#[derive(Deserialize)]
struct NicheRow {
    id: Uuid,
    niches: Vec<String>,
}

pub async fn load_niche_shops(
    store: &SurrealStore,
    tenant_id: Uuid,
    list: &ListFilter,
) -> Result<Vec<Uuid>> {
    if list.get_search_words().is_empty() {
        return Ok(Vec::new());
    }
    let vars = json!({ "tenant_id": tenant_id });
    let rows: Vec<NicheRow> = store.load_rows(SHOP_NICHES, vars).await?;
    let found = rows.iter().filter(|row| list.is_niche_match(&row.niches));
    Ok(found.map(|row| row.id).collect())
}

pub async fn load_niches(
    store: &SurrealStore,
    tenant_id: Uuid,
    limit: usize,
) -> Result<Vec<String>> {
    let vars = json!({ "tenant_id": tenant_id });
    let shop_niches = store.load_rows(NICHES_WITH_ADS, vars).await?;
    Ok(build_top_niches(shop_niches, limit))
}

pub async fn load_niche_domains(
    store: &SurrealStore,
    tenant_id: Uuid,
    niche: &str,
) -> Result<Vec<String>> {
    let vars = json!({ "tenant_id": tenant_id, "niche": niche });
    store.load_rows(NICHE_DOMAINS, vars).await
}
