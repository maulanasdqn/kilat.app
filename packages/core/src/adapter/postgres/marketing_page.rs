use sqlx::postgres::PgRow;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::map_sqlx_error;
use crate::domain::list_page::{ItemPage, ListFilter};
use crate::domain::marketing::{Ad, Product};
use crate::domain::port::Result;

const PRODUCT_WHERE: &str = "FROM products WHERE tenant_id = $1 \
    AND ($2::text IS NULL OR source = $2) \
    AND ($3::text IS NULL OR title ILIKE $3)";
const PRODUCT_ORDER: &str = "ORDER BY sold_count DESC NULLS LAST, updated_at DESC, id";

const AD_WHERE: &str = "FROM ads WHERE tenant_id = $1 \
    AND ($2::text IS NULL OR source = $2) \
    AND ($3::text IS NULL OR title ILIKE $3 OR brand ILIKE $3 OR body ILIKE $3)";
const AD_ORDER: &str = "ORDER BY click_rate DESC NULLS LAST, created_at DESC, id";

pub struct PageQuery<'a> {
    pub tenant_id: Uuid,
    pub filter: &'a ListFilter,
    pub condition: &'static str,
    pub order: &'static str,
}

async fn load_total(pool: &PgPool, query: &PageQuery<'_>) -> Result<i64> {
    let sql = format!("SELECT COUNT(*) {}", query.condition);
    sqlx::query_scalar(&sql)
        .bind(query.tenant_id)
        .bind(query.filter.source.as_deref())
        .bind(query.filter.like_pattern())
        .fetch_one(pool)
        .await
        .map_err(map_sqlx_error)
}

async fn load_page<T>(pool: &PgPool, query: PageQuery<'_>) -> Result<ItemPage<T>>
where
    T: for<'row> FromRow<'row, PgRow> + Send + Unpin,
{
    let total = load_total(pool, &query).await?;
    let sql = format!(
        "SELECT * {} {} LIMIT $4 OFFSET $5",
        query.condition, query.order
    );
    let items = sqlx::query_as(&sql)
        .bind(query.tenant_id)
        .bind(query.filter.source.as_deref())
        .bind(query.filter.like_pattern())
        .bind(query.filter.per_page)
        .bind(query.filter.offset())
        .fetch_all(pool)
        .await
        .map_err(map_sqlx_error)?;
    Ok(ItemPage { items, total })
}

pub async fn load_product_page(
    pool: &PgPool,
    tenant_id: Uuid,
    filter: &ListFilter,
) -> Result<ItemPage<Product>> {
    let query = PageQuery {
        tenant_id,
        filter,
        condition: PRODUCT_WHERE,
        order: PRODUCT_ORDER,
    };
    load_page(pool, query).await
}

pub async fn load_ad_page(
    pool: &PgPool,
    tenant_id: Uuid,
    filter: &ListFilter,
) -> Result<ItemPage<Ad>> {
    let query = PageQuery {
        tenant_id,
        filter,
        condition: AD_WHERE,
        order: AD_ORDER,
    };
    load_page(pool, query).await
}
