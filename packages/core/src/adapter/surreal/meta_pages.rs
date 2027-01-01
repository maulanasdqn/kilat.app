use serde::Deserialize;
use serde_json::json;

use crate::adapter::surreal::SurrealStore;
use crate::domain::port::Result;

const SAVE_META_PAGE: &str = "UPSERT type::record('meta_pages', $handle) \
    SET page_id = $page_id, found_at = time::now()";
const FIND_META_PAGE: &str = "SELECT page_id FROM type::record('meta_pages', $handle)";

#[derive(Debug, Deserialize)]
struct MetaPageRow {
    page_id: Option<String>,
}

pub async fn save_meta_page(store: &SurrealStore, handle: &str, page_id: &str) -> Result<()> {
    let vars = json!({ "handle": handle, "page_id": page_id });
    store.run(SAVE_META_PAGE, vars).await
}

pub async fn find_meta_page(store: &SurrealStore, handle: &str) -> Result<Option<String>> {
    let vars = json!({ "handle": handle });
    let found: Option<MetaPageRow> = store.find_row(FIND_META_PAGE, vars).await?;
    Ok(found.and_then(|row| row.page_id))
}
