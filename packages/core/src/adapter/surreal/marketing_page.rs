use serde::de::DeserializeOwned;
use serde_json::json;
use uuid::Uuid;

use super::{SurrealStore, ROW_FIELDS};
use crate::domain::list_page::{ItemPage, ListFilter};
use crate::domain::marketing::{Ad, Product};
use crate::domain::port::Result;

const PRODUCT_WHERE: &str = "tenant_id = $tenant_id AND (!$source OR source = $source) \
    AND (!$search OR string::contains(string::lowercase(title), $search))";
const PRODUCT_ORDER: &str = "sold_rank DESC, updated_at DESC";
const PRODUCT_EXTRA: &str = "sold_count ?? -1 AS sold_rank";

const AD_WHERE: &str = "tenant_id = $tenant_id AND (!$source OR source = $source) \
    AND (!$search OR string::contains(string::lowercase(title), $search) \
        OR string::contains(string::lowercase(brand ?? ''), $search) \
        OR string::contains(string::lowercase(body ?? ''), $search))";
const AD_ORDER: &str = "click_rank DESC, created_at DESC";
const AD_EXTRA: &str = "click_rate ?? -1.0 AS click_rank";

struct PageQuery<'a> {
    table: &'static str,
    condition: &'static str,
    order: &'static str,
    extra: &'static str,
    tenant_id: Uuid,
    filter: &'a ListFilter,
}

async fn load_page<T: DeserializeOwned>(
    store: &SurrealStore,
    query: PageQuery<'_>,
) -> Result<ItemPage<T>> {
    let filter = query.filter;
    let vars = json!({
        "tenant_id": query.tenant_id,
        "source": filter.source,
        "search": filter.search.as_deref().map(str::to_lowercase),
        "limit": filter.per_page,
        "offset": filter.offset(),
    });
    let count_query = format!(
        "RETURN count(SELECT id FROM {} WHERE {})",
        query.table, query.condition
    );
    let total = store.load_count(&count_query, vars.clone()).await?;
    let rows_query = format!(
        "SELECT {ROW_FIELDS}, {} FROM {} WHERE {} ORDER BY {} LIMIT $limit START $offset",
        query.extra, query.table, query.condition, query.order
    );
    let items = store.load_rows(&rows_query, vars).await?;
    Ok(ItemPage { items, total })
}

pub async fn load_product_page(
    store: &SurrealStore,
    tenant_id: Uuid,
    filter: &ListFilter,
) -> Result<ItemPage<Product>> {
    let query = PageQuery {
        table: "products",
        condition: PRODUCT_WHERE,
        order: PRODUCT_ORDER,
        extra: PRODUCT_EXTRA,
        tenant_id,
        filter,
    };
    load_page(store, query).await
}

pub async fn load_ad_page(
    store: &SurrealStore,
    tenant_id: Uuid,
    filter: &ListFilter,
) -> Result<ItemPage<Ad>> {
    let query = PageQuery {
        table: "ads",
        condition: AD_WHERE,
        order: AD_ORDER,
        extra: AD_EXTRA,
        tenant_id,
        filter,
    };
    load_page(store, query).await
}
