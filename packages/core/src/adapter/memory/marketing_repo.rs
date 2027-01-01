use std::cmp::Reverse;
use std::sync::Mutex;

use async_trait::async_trait;
use chrono::Utc;
use uuid::Uuid;

use super::ad_version::{build_ad_row, build_version_cards, find_versions, is_age_match};
use super::advertiser_list::{build_advertisers, is_ad_match, is_in_countries};
use super::currency_list::list_codes;
use super::found_words::FoundWords;
use super::lock;
use super::product_page::build_product_page;
use super::row_page::{build_page, to_limit};
use crate::domain::ad_list::{AdFilter, AdSort, Advertiser, AdvertiserFilter};
use crate::domain::brand_mix::sort_by_brand_turn;
use crate::domain::list_page::ItemPage;
use crate::domain::marketing::{
    Ad, AdDraft, Product, ProductDraft, ProductSnapshot, Technique, TechniqueDraft,
};
use crate::domain::marketing_port::MarketingRepository;
use crate::domain::niche::build_top_niches;
use crate::domain::port::Result;
use crate::domain::product_change::find_ad_product;
use crate::domain::product_colors::ProductColors;
use crate::domain::product_list::ProductFilter;

#[derive(Default)]
pub struct MemoryMarketingRepository {
    pub(super) products: Mutex<Vec<Product>>,
    pub(super) ads: Mutex<Vec<Ad>>,
    techniques: Mutex<Vec<Technique>>,
    found_words: FoundWords,
}

impl MemoryMarketingRepository {
    pub fn add_shop_product(&self, product: &Product) {
        lock(&self.products).push(product.clone());
    }
}

#[async_trait]
impl MarketingRepository for MemoryMarketingRepository {
    async fn save_product(&self, tenant_id: Uuid, draft: &ProductDraft) -> Result<Product> {
        let product = Product {
            id: Uuid::new_v4(),
            age_days: None,
            image_key: None,
            place_move: None,
            was_price: None,
            back: None,
            colors: ProductColors::default(),
            tenant_id,
            shop_id: None,
            details: draft.clone(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        lock(&self.products).push(product.clone());
        Ok(product)
    }

    async fn find_product(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Product>> {
        let rows = lock(&self.products);
        let product = rows
            .iter()
            .find(|row| row.tenant_id == tenant_id && row.id == id);
        Ok(product.cloned())
    }

    async fn find_ad_product(&self, ad: &Ad) -> Result<Option<Product>> {
        let mut rows = lock(&self.products).clone();
        rows.retain(|row| row.tenant_id == ad.tenant_id);
        Ok(find_ad_product(ad, rows))
    }

    async fn list_products(
        &self,
        tenant_id: Uuid,
        filter: &ProductFilter,
    ) -> Result<ItemPage<Product>> {
        let rows = lock(&self.products);
        let owned = rows.iter().filter(|row| row.tenant_id == tenant_id);
        Ok(build_product_page(owned.collect(), filter))
    }

    async fn list_currencies(
        &self,
        tenant_id: Uuid,
        filter: &ProductFilter,
    ) -> Result<Vec<String>> {
        Ok(list_codes(&lock(&self.products), tenant_id, filter))
    }

    async fn list_snapshots(&self, tenant_id: Uuid, id: Uuid) -> Result<Vec<ProductSnapshot>> {
        let product = self.find_product(tenant_id, id).await?;
        let snapshot = product.map(|row| ProductSnapshot {
            price: row.details.price,
            sold_count: row.details.sold_count,
            sales_rank: row.details.sales_rank,
            lowest_price: row.details.stock.lowest_price,
            captured_at: row.updated_at,
        });
        Ok(snapshot.into_iter().collect())
    }

    async fn save_ad(&self, tenant_id: Uuid, draft: &AdDraft) -> Result<Ad> {
        let ad = build_ad_row(tenant_id, draft);
        lock(&self.ads).push(ad.clone());
        Ok(ad)
    }

    async fn save_found_word(&self, _: Uuid, ids: &[Uuid], word: &str) -> Result<()> {
        self.found_words.add(ids, word);
        Ok(())
    }

    async fn find_ad(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Ad>> {
        let rows = lock(&self.ads);
        let ad = rows
            .iter()
            .find(|row| row.tenant_id == tenant_id && row.id == id);
        Ok(ad.cloned())
    }

    async fn list_ads(&self, tenant_id: Uuid, filter: &AdFilter) -> Result<ItemPage<Ad>> {
        let rows = lock(&self.ads);
        let owned = rows.iter().filter(|row| row.tenant_id == tenant_id);
        let words = &self.found_words;
        let matched = owned.filter(|row| is_ad_match(row, filter) || words.is_match(row, filter));
        let cards = build_version_cards(matched);
        let matched = cards.iter().filter(|row| is_age_match(row, filter));
        let mut matched: Vec<&Ad> = matched.collect();
        match filter.sort {
            AdSort::Recent => {}
            AdSort::Running => matched.sort_by_key(|row| Reverse(row.days_running)),
            AdSort::Newest => matched.sort_by_key(|row| Reverse(row.details.started_at)),
        }
        let mixed = sort_by_brand_turn(matched, |ad| find_brand_key(ad));
        Ok(build_page(mixed, &filter.list))
    }

    async fn list_versions(&self, tenant_id: Uuid, id: Uuid) -> Result<Vec<Ad>> {
        let Some(ad) = self.find_ad(tenant_id, id).await? else {
            return Ok(Vec::new());
        };
        let rows = lock(&self.ads);
        let owned = rows.iter().filter(|row| row.tenant_id == tenant_id);
        Ok(find_versions(owned, &ad))
    }

    async fn list_advertisers(
        &self,
        tenant_id: Uuid,
        filter: &AdvertiserFilter,
    ) -> Result<ItemPage<Advertiser>> {
        let rows = lock(&self.ads);
        let owned = rows
            .iter()
            .filter(|row| row.tenant_id == tenant_id && is_in_countries(row, &filter.countries));
        let advertisers = build_advertisers(build_version_cards(owned).iter());
        let matched = advertisers
            .iter()
            .filter(|row| filter.is_row_match(row))
            .collect();
        Ok(build_page(matched, &filter.list))
    }

    async fn create_technique(&self, ad: &Ad, draft: &TechniqueDraft) -> Result<Technique> {
        let technique = Technique {
            id: Uuid::new_v4(),
            tenant_id: ad.tenant_id,
            ad_id: ad.id,
            details: draft.clone(),
            created_at: Utc::now(),
        };
        lock(&self.techniques).push(technique.clone());
        Ok(technique)
    }

    async fn find_technique(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Technique>> {
        let rows = lock(&self.techniques);
        let technique = rows
            .iter()
            .find(|row| row.tenant_id == tenant_id && row.id == id);
        Ok(technique.cloned())
    }

    async fn find_ad_technique(&self, tenant_id: Uuid, ad_id: Uuid) -> Result<Option<Technique>> {
        let rows = lock(&self.techniques);
        let technique = rows
            .iter()
            .rev()
            .find(|row| row.tenant_id == tenant_id && row.ad_id == ad_id);
        Ok(technique.cloned())
    }

    async fn list_techniques(&self, tenant_id: Uuid, limit: i64) -> Result<Vec<Technique>> {
        let rows = lock(&self.techniques);
        let owned = rows.iter().filter(|row| row.tenant_id == tenant_id);
        Ok(owned.take(to_limit(limit)).cloned().collect())
    }

    async fn list_ad_types(&self, tenant_id: Uuid, countries: &[String]) -> Result<Vec<String>> {
        let rows = lock(&self.ads);
        let owned = rows.iter().filter(|row| row.tenant_id == tenant_id);
        let near = owned.filter(|row| is_in_countries(row, countries));
        let types = near.map(|row| row.product_types.clone()).collect();
        Ok(build_top_niches(types, usize::MAX))
    }
}

fn find_brand_key(ad: &Ad) -> String {
    let brand = ad.details.brand.as_deref().unwrap_or_default();
    match brand.trim().to_lowercase() {
        key if key.is_empty() => ad.id.to_string(),
        key => key,
    }
}
