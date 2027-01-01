use async_trait::async_trait;
use serde_json::json;
use uuid::Uuid;

use super::ad_page::{find_ad_row, load_ad_page, load_ad_rows, load_versions};
use super::ad_save::{save_ad_row, save_word};
use super::ad_types::load_ad_types;
use super::brand_query::load_advertiser_page;
use super::marketing_page::{load_currencies, load_product_page};
use super::product_save::{save_product_row, ProductOwner};
use super::{SurrealStore, ROW_FIELDS};
use crate::domain::ad_list::{AdFilter, Advertiser, AdvertiserFilter};
use crate::domain::list_page::ItemPage;
use crate::domain::marketing::{
    Ad, AdDraft, Product, ProductDraft, ProductSnapshot, Technique, TechniqueDraft,
};
use crate::domain::marketing_port::MarketingRepository;
use crate::domain::port::Result;
use crate::domain::product_list::ProductFilter;

#[path = "ad_product.rs"]
mod ad_product;

use ad_product::load_ad_product;

pub struct SurrealMarketingRepository {
    store: SurrealStore,
}

impl SurrealMarketingRepository {
    pub(super) fn store(&self) -> &SurrealStore {
        &self.store
    }

    pub fn new(store: SurrealStore) -> Self {
        Self { store }
    }

    async fn find_owned<T: serde::de::DeserializeOwned>(
        &self,
        table: &str,
        tenant_id: Uuid,
        id: Uuid,
    ) -> Result<Option<T>> {
        let query = format!(
            "SELECT {ROW_FIELDS} FROM type::record($table, <uuid>$id) WHERE tenant_id = $tenant_id"
        );
        let vars = json!({ "table": table, "id": id, "tenant_id": tenant_id });
        self.store.find_row(&query, vars).await
    }
}

#[async_trait]
impl MarketingRepository for SurrealMarketingRepository {
    async fn save_product(&self, tenant_id: Uuid, draft: &ProductDraft) -> Result<Product> {
        let owner = ProductOwner {
            tenant_id,
            shop_id: None,
        };
        save_product_row(&self.store, owner, draft).await
    }

    async fn find_product(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Product>> {
        self.find_owned("products", tenant_id, id).await
    }

    async fn find_ad_product(&self, ad: &Ad) -> Result<Option<Product>> {
        load_ad_product(&self.store, ad).await
    }

    async fn list_products(
        &self,
        tenant_id: Uuid,
        filter: &ProductFilter,
    ) -> Result<ItemPage<Product>> {
        load_product_page(&self.store, tenant_id, filter).await
    }

    async fn list_currencies(
        &self,
        tenant_id: Uuid,
        filter: &ProductFilter,
    ) -> Result<Vec<String>> {
        load_currencies(&self.store, tenant_id, filter).await
    }

    async fn list_snapshots(&self, tenant_id: Uuid, id: Uuid) -> Result<Vec<ProductSnapshot>> {
        if self.find_product(tenant_id, id).await?.is_none() {
            return Ok(Vec::new());
        }
        let query = "SELECT price, sold_count, sales_rank, lowest_price, captured_at FROM product_snapshots \
            WHERE product_id = $product_id ORDER BY captured_at";
        self.store
            .load_rows(query, json!({ "product_id": id }))
            .await
    }

    async fn save_ad(&self, tenant_id: Uuid, draft: &AdDraft) -> Result<Ad> {
        save_ad_row(&self.store, tenant_id, draft).await
    }

    async fn save_found_word(&self, tenant_id: Uuid, ids: &[Uuid], word: &str) -> Result<()> {
        save_word(&self.store, tenant_id, ids, word).await
    }

    async fn find_ad(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Ad>> {
        find_ad_row(&self.store, tenant_id, id).await
    }

    async fn find_ads(&self, tenant_id: Uuid, ids: &[Uuid]) -> Result<Vec<Ad>> {
        load_ad_rows(&self.store, tenant_id, ids).await
    }

    async fn list_ads(&self, tenant_id: Uuid, filter: &AdFilter) -> Result<ItemPage<Ad>> {
        load_ad_page(&self.store, tenant_id, filter).await
    }

    async fn list_versions(&self, tenant_id: Uuid, id: Uuid) -> Result<Vec<Ad>> {
        load_versions(&self.store, tenant_id, id).await
    }

    async fn list_advertisers(
        &self,
        tenant_id: Uuid,
        filter: &AdvertiserFilter,
    ) -> Result<ItemPage<Advertiser>> {
        load_advertiser_page(&self.store, tenant_id, filter).await
    }

    async fn create_technique(&self, ad: &Ad, draft: &TechniqueDraft) -> Result<Technique> {
        let query = format!(
            "CREATE type::record('techniques', rand::uuid::v4()) SET tenant_id = $tenant_id, \
             ad_id = $ad_id, hook = $draft.hook, offer = $draft.offer, \
             call_to_action = $draft.call_to_action, format = $draft.format, \
             emotion = $draft.emotion, summary = $draft.summary, created_at = time::now() \
             RETURN {ROW_FIELDS}"
        );
        let vars = json!({ "tenant_id": ad.tenant_id, "ad_id": ad.id, "draft": draft });
        let created = self.store.find_row(&query, vars).await?;
        created.ok_or_else(|| anyhow::anyhow!("SurrealDB returned no technique row.").into())
    }

    async fn find_technique(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Technique>> {
        self.find_owned("techniques", tenant_id, id).await
    }

    async fn find_ad_technique(&self, tenant_id: Uuid, ad_id: Uuid) -> Result<Option<Technique>> {
        let query = format!(
            "SELECT {ROW_FIELDS} FROM techniques WHERE tenant_id = $tenant_id \
             AND ad_id = $ad_id ORDER BY created_at DESC LIMIT 1"
        );
        let vars = json!({ "tenant_id": tenant_id, "ad_id": ad_id });
        self.store.find_row(&query, vars).await
    }

    async fn list_techniques(&self, tenant_id: Uuid, limit: i64) -> Result<Vec<Technique>> {
        let query = format!(
            "SELECT {ROW_FIELDS} FROM techniques WHERE tenant_id = $tenant_id \
             ORDER BY created_at DESC LIMIT $limit"
        );
        let vars = json!({ "tenant_id": tenant_id, "limit": limit });
        self.store.load_rows(&query, vars).await
    }
    async fn list_ad_types(&self, tenant_id: Uuid, countries: &[String]) -> Result<Vec<String>> {
        load_ad_types(&self.store, tenant_id, countries).await
    }
}
