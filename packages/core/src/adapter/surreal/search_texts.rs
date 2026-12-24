use serde::Deserialize;
use serde_json::{json, Value};

use super::SurrealStore;
use crate::domain::port::Result;
use crate::domain::text_fold::build_search_text;

const BATCH_ROWS: usize = 500;
const LIST_PRODUCTS: &str = "SELECT record::id(id) AS id, title AS name, shop_name AS other \
    FROM products WHERE title_text IS NONE LIMIT $limit";
const SAVE_PRODUCTS: &str = "FOR $row IN $rows { UPDATE type::record('products', <uuid>$row.id) \
    SET title_text = $row.name, shop_text = $row.other RETURN NONE; };";
const LIST_SHOPS: &str = "SELECT record::id(id) AS id, name, domain AS other \
    FROM shops WHERE search_text IS NONE LIMIT $limit";
const SAVE_SHOPS: &str = "FOR $row IN $rows { UPDATE type::record('shops', <uuid>$row.id) \
    SET search_text = $row.name + '\\n' + $row.other RETURN NONE; };";

#[derive(Deserialize)]
struct PlainRow {
    id: uuid::Uuid,
    name: Option<String>,
    other: Option<String>,
}

fn build_text_row(row: &PlainRow) -> Value {
    json!({
        "id": row.id,
        "name": build_search_text(&[row.name.as_deref()]),
        "other": build_search_text(&[row.other.as_deref()]),
    })
}

async fn save_batches(store: &SurrealStore, (list, save): (&str, &str)) -> Result<usize> {
    let mut saved = 0;
    loop {
        let found: Vec<PlainRow> = store
            .load_rows(list, json!({ "limit": BATCH_ROWS }))
            .await?;
        let rows: Vec<Value> = found.iter().map(build_text_row).collect();
        store.run(save, json!({ "rows": rows })).await?;
        saved += found.len();
        if found.len() < BATCH_ROWS {
            return Ok(saved);
        }
    }
}

pub async fn save_missing_texts(store: &SurrealStore) -> Result<usize> {
    let products = save_batches(store, (LIST_PRODUCTS, SAVE_PRODUCTS)).await?;
    let shops = save_batches(store, (LIST_SHOPS, SAVE_SHOPS)).await?;
    Ok(products + shops)
}
