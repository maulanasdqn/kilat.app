use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::json;
use uuid::Uuid;

use super::niche_query::{load_niche_domains, load_niche_shops, load_niches};
use super::price_drop::load_price_drops;
use super::product_save::{save_product_row, ProductOwner};
use super::shop_query::{find_shop_summary, load_shop_page, load_shop_products, load_tracked_ids};
use super::{SurrealStore, ROW_FIELDS};
use crate::domain::brand_index::format_name_key;
use crate::domain::list_page::{ItemPage, ListFilter};
use crate::domain::marketing::{Product, ProductDraft};
use crate::domain::port::Result;
use crate::domain::shop::{
    list_domain_forms, Shop, ShopDraft, ShopReader, ShopSnapshot, ShopTracking,
};
use crate::domain::shop_figures::ShopFigures;
use crate::domain::shop_list::{ShopFilter, ShopProductFilter, ShopSummary};
use crate::domain::shop_port::ShopRepository;
use crate::domain::text_fold::build_search_text;
use crate::domain::tiktok_profile::{TikTokFigures, TikTokProfile};
use crate::domain::week_change::PriceDrop;

#[path = "shop_figures.rs"]
mod shop_figures;

#[path = "meta_pages.rs"]
mod meta_pages;

#[path = "tiktok_profiles.rs"]
mod tiktok_profiles;

#[path = "product_color_repo.rs"]
mod product_color_repo;

#[path = "product_stock_repo.rs"]
mod product_stock_repo;

use shop_figures::load_shop_figures;

const SAVE_SHOP: &str = "LET $found = (SELECT VALUE id FROM shops \
        WHERE tenant_id = $tenant_id AND domain = $draft.domain LIMIT 1)[0]; \
    LET $saved = UPSERT ONLY ($found ?? type::record('shops', rand::uuid::v4())) SET \
        tenant_id = $tenant_id, source = $draft.source, domain = $draft.domain, \
        name = $draft.name, search_text = $search_text, currency = $draft.currency, country = $draft.country, \
        description = $draft.description, product_count = $draft.product_count, \
        ship_country_count = $draft.ship_country_count, niches = $draft.niches ?? [], \
        opened_at = IF $draft.opened_at THEN <datetime>$draft.opened_at ELSE opened_at END, \
        stack = $draft.stack ?? stack, \
        created_at = created_at ?? time::now(), updated_at = time::now(); \
    CREATE type::record('shop_snapshots', rand::uuid::v4()) SET \
        shop_id = <string>record::id($saved.id), product_count = $saved.product_count, \
        captured_at = time::now();";

const TRACK_SHOP: &str = "UPSERT type::record('shop_follows', [$tenant_id, $shop_id]) SET \
    tenant_id = $tenant_id, shop_id = $shop_id, created_at = created_at ?? time::now() RETURN NONE";
const UNTRACK_SHOP: &str = "DELETE type::record('shop_follows', [$tenant_id, $shop_id])";

pub struct SurrealShopRepository {
    store: SurrealStore,
}

impl SurrealShopRepository {
    pub fn new(store: SurrealStore) -> Self {
        Self { store }
    }
}

#[async_trait]
impl ShopRepository for SurrealShopRepository {
    async fn save_shop(&self, tenant_id: Uuid, draft: &ShopDraft) -> Result<Shop> {
        let query = format!("{SAVE_SHOP} SELECT {ROW_FIELDS} FROM ONLY $saved.id;");
        let search_text = build_search_text(&[Some(&draft.name), Some(&draft.domain)]);
        let vars = json!({ "tenant_id": tenant_id, "draft": draft, "search_text": search_text });
        let saved = self.store.find_row(&query, vars).await?;
        saved.ok_or_else(|| anyhow::anyhow!("SurrealDB returned no shop row.").into())
    }

    async fn load_shop_figures(&self, shop: &Shop) -> Result<ShopFigures> {
        load_shop_figures(&self.store, shop).await
    }

    async fn save_meta_page(&self, handle: &str, page_id: &str) -> Result<()> {
        meta_pages::save_meta_page(&self.store, handle, page_id).await
    }

    async fn find_meta_page(&self, handle: &str) -> Result<Option<String>> {
        meta_pages::find_meta_page(&self.store, handle).await
    }

    async fn save_tiktok_profile(&self, profile: &TikTokProfile) -> Result<()> {
        tiktok_profiles::save_tiktok_profile(&self.store, profile).await
    }

    async fn load_tiktok_figures(&self, handle: &str) -> Result<TikTokFigures> {
        tiktok_profiles::load_tiktok_figures(&self.store, handle).await
    }

    async fn save_shop_product(&self, shop: &Shop, draft: &ProductDraft) -> Result<Product> {
        let owner = ProductOwner {
            tenant_id: shop.tenant_id,
            shop_id: Some(shop.id),
        };
        save_product_row(&self.store, owner, draft).await
    }

    async fn find_shop(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Shop>> {
        let query = format!(
            "SELECT {ROW_FIELDS} FROM type::record('shops', <uuid>$id) WHERE tenant_id = $tenant_id"
        );
        let vars = json!({ "id": id, "tenant_id": tenant_id });
        self.store.find_row(&query, vars).await
    }

    async fn find_shop_domain(&self, tenant_id: Uuid, domain: &str) -> Result<Option<Shop>> {
        let query = format!(
            "SELECT {ROW_FIELDS} FROM shops WHERE tenant_id = $tenant_id AND domain IN $domains LIMIT 1"
        );
        let vars = json!({ "tenant_id": tenant_id, "domains": list_domain_forms(domain) });
        self.store.find_row(&query, vars).await
    }

    async fn save_shop_tracking(
        &self,
        shop: &Shop,
        workspace_id: Uuid,
        tracking: ShopTracking,
    ) -> Result<Shop> {
        let query = match tracking {
            ShopTracking::Tracked => TRACK_SHOP,
            ShopTracking::Untracked => UNTRACK_SHOP,
        };
        let vars = json!({ "tenant_id": workspace_id, "shop_id": shop.id });
        self.store.run(query, vars).await?;
        Ok(Shop {
            is_tracked: tracking.is_tracked(),
            ..shop.clone()
        })
    }

    async fn list_price_drops(
        &self,
        shop_ids: &[Uuid],
        since: DateTime<Utc>,
    ) -> Result<Vec<PriceDrop>> {
        load_price_drops(&self.store, shop_ids, since).await
    }

    async fn list_niches(&self, tenant_id: Uuid, limit: usize) -> Result<Vec<String>> {
        load_niches(&self.store, tenant_id, limit).await
    }

    async fn list_niche_shops(&self, tenant_id: Uuid, list: &ListFilter) -> Result<Vec<Uuid>> {
        load_niche_shops(&self.store, tenant_id, list).await
    }

    async fn list_niche_domains(&self, tenant_id: Uuid, niche: &str) -> Result<Vec<String>> {
        load_niche_domains(&self.store, tenant_id, niche).await
    }

    async fn list_tracked_ids(&self, workspace_id: Uuid) -> Result<Vec<Uuid>> {
        load_tracked_ids(&self.store, workspace_id).await
    }

    async fn list_named_shops(&self, tenant_id: Uuid, names: &[String]) -> Result<Vec<Shop>> {
        if names.is_empty() {
            return Ok(Vec::new());
        }
        let query = format!(
            "SELECT {ROW_FIELDS} FROM shops WHERE tenant_id = $tenant_id \
             AND string::lowercase(string::trim(name)) IN $names"
        );
        let names: Vec<String> = names.iter().map(|name| format_name_key(name)).collect();
        let vars = json!({ "tenant_id": tenant_id, "names": names });
        self.store.load_rows(&query, vars).await
    }

    async fn list_tracked_domains(&self, tenant_id: Uuid) -> Result<Vec<String>> {
        let query = "LET $tracked = array::distinct(SELECT VALUE shop_id FROM shop_follows); \
            SELECT VALUE domain FROM shops \
            WHERE tenant_id = $tenant_id AND <string>record::id(id) IN $tracked ORDER BY domain";
        self.store
            .load_rows(query, json!({ "tenant_id": tenant_id }))
            .await
    }

    async fn list_shops(
        &self,
        reader: ShopReader,
        filter: &ShopFilter,
    ) -> Result<ItemPage<ShopSummary>> {
        load_shop_page(&self.store, reader, filter).await
    }

    async fn find_shop_summary(&self, reader: ShopReader, id: Uuid) -> Result<Option<ShopSummary>> {
        find_shop_summary(&self.store, reader, id).await
    }

    async fn list_shop_snapshots(&self, tenant_id: Uuid, id: Uuid) -> Result<Vec<ShopSnapshot>> {
        if self.find_shop(tenant_id, id).await?.is_none() {
            return Ok(Vec::new());
        }
        let query = "SELECT product_count, captured_at FROM shop_snapshots \
            WHERE shop_id = $shop_id ORDER BY captured_at";
        self.store.load_rows(query, json!({ "shop_id": id })).await
    }

    async fn list_shop_products(
        &self,
        shop: &Shop,
        filter: &ShopProductFilter,
    ) -> Result<ItemPage<Product>> {
        load_shop_products(&self.store, shop, filter).await
    }
}
