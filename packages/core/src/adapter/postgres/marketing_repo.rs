use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use super::map_sqlx_error;
use crate::domain::marketing::{
    Ad, AdDraft, Product, ProductDraft, ProductSnapshot, Technique, TechniqueDraft,
};
use crate::domain::marketing_port::MarketingRepository;
use crate::domain::port::Result;

const SAVE_PRODUCT: &str = "WITH saved AS ( \
    INSERT INTO products (tenant_id, source, source_url, title, price, currency, sold_count, \
        rating, shop_name, image_url, description) \
    VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) \
    ON CONFLICT (tenant_id, source_url) DO UPDATE SET source = EXCLUDED.source, \
        title = EXCLUDED.title, price = EXCLUDED.price, currency = EXCLUDED.currency, \
        sold_count = EXCLUDED.sold_count, rating = EXCLUDED.rating, \
        shop_name = EXCLUDED.shop_name, image_url = EXCLUDED.image_url, \
        description = EXCLUDED.description, updated_at = NOW() \
    RETURNING *), \
    snapshot AS (INSERT INTO product_snapshots (product_id, price, sold_count) \
        SELECT id, price, sold_count FROM saved) \
    SELECT * FROM saved";

const SAVE_AD: &str = "INSERT INTO ads (tenant_id, source, source_url, title, brand, body, \
        landing_url, video_url, industry, objective, like_count, click_rate) \
    VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12) \
    ON CONFLICT (tenant_id, source_url) DO UPDATE SET source = EXCLUDED.source, \
        title = EXCLUDED.title, brand = EXCLUDED.brand, body = EXCLUDED.body, \
        landing_url = EXCLUDED.landing_url, video_url = EXCLUDED.video_url, \
        industry = EXCLUDED.industry, objective = EXCLUDED.objective, \
        like_count = EXCLUDED.like_count, click_rate = EXCLUDED.click_rate \
    RETURNING *";

const CREATE_TECHNIQUE: &str = "INSERT INTO techniques \
        (tenant_id, ad_id, hook, offer, call_to_action, format, emotion, summary) \
    VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING *";

pub struct PgMarketingRepository {
    pool: PgPool,
}

impl PgMarketingRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl MarketingRepository for PgMarketingRepository {
    async fn save_product(&self, tenant_id: Uuid, draft: &ProductDraft) -> Result<Product> {
        sqlx::query_as(SAVE_PRODUCT)
            .bind(tenant_id)
            .bind(&draft.source)
            .bind(&draft.source_url)
            .bind(&draft.title)
            .bind(draft.price)
            .bind(&draft.currency)
            .bind(draft.sold_count)
            .bind(draft.rating)
            .bind(&draft.shop_name)
            .bind(&draft.image_url)
            .bind(&draft.description)
            .fetch_one(&self.pool)
            .await
            .map_err(map_sqlx_error)
    }

    async fn find_product(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Product>> {
        sqlx::query_as("SELECT * FROM products WHERE tenant_id = $1 AND id = $2")
            .bind(tenant_id)
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(map_sqlx_error)
    }

    async fn list_products(&self, tenant_id: Uuid, limit: i64) -> Result<Vec<Product>> {
        sqlx::query_as(
            "SELECT * FROM products WHERE tenant_id = $1 \
             ORDER BY sold_count DESC NULLS LAST, updated_at DESC LIMIT $2",
        )
        .bind(tenant_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_error)
    }

    async fn list_snapshots(&self, tenant_id: Uuid, id: Uuid) -> Result<Vec<ProductSnapshot>> {
        sqlx::query_as(
            "SELECT s.price, s.sold_count, s.captured_at FROM product_snapshots s \
             JOIN products p ON p.id = s.product_id \
             WHERE p.tenant_id = $1 AND p.id = $2 ORDER BY s.captured_at",
        )
        .bind(tenant_id)
        .bind(id)
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_error)
    }

    async fn save_ad(&self, tenant_id: Uuid, draft: &AdDraft) -> Result<Ad> {
        sqlx::query_as(SAVE_AD)
            .bind(tenant_id)
            .bind(&draft.source)
            .bind(&draft.source_url)
            .bind(&draft.title)
            .bind(&draft.brand)
            .bind(&draft.body)
            .bind(&draft.landing_url)
            .bind(&draft.video_url)
            .bind(&draft.industry)
            .bind(&draft.objective)
            .bind(draft.like_count)
            .bind(draft.click_rate)
            .fetch_one(&self.pool)
            .await
            .map_err(map_sqlx_error)
    }

    async fn find_ad(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Ad>> {
        sqlx::query_as("SELECT * FROM ads WHERE tenant_id = $1 AND id = $2")
            .bind(tenant_id)
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(map_sqlx_error)
    }

    async fn list_ads(&self, tenant_id: Uuid, limit: i64) -> Result<Vec<Ad>> {
        sqlx::query_as(
            "SELECT * FROM ads WHERE tenant_id = $1 \
             ORDER BY click_rate DESC NULLS LAST, created_at DESC LIMIT $2",
        )
        .bind(tenant_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_error)
    }

    async fn create_technique(&self, ad: &Ad, draft: &TechniqueDraft) -> Result<Technique> {
        sqlx::query_as(CREATE_TECHNIQUE)
            .bind(ad.tenant_id)
            .bind(ad.id)
            .bind(&draft.hook)
            .bind(&draft.offer)
            .bind(&draft.call_to_action)
            .bind(&draft.format)
            .bind(&draft.emotion)
            .bind(&draft.summary)
            .fetch_one(&self.pool)
            .await
            .map_err(map_sqlx_error)
    }

    async fn find_technique(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Technique>> {
        sqlx::query_as("SELECT * FROM techniques WHERE tenant_id = $1 AND id = $2")
            .bind(tenant_id)
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(map_sqlx_error)
    }

    async fn list_techniques(&self, tenant_id: Uuid, limit: i64) -> Result<Vec<Technique>> {
        sqlx::query_as(
            "SELECT * FROM techniques WHERE tenant_id = $1 ORDER BY created_at DESC LIMIT $2",
        )
        .bind(tenant_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_error)
    }
}
