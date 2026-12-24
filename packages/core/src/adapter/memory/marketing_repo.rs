use std::collections::BTreeSet;
use std::sync::Mutex;

use async_trait::async_trait;
use chrono::Utc;
use uuid::Uuid;

use super::ad_version::{find_versions, group_versions, is_age_match};
use super::advertiser_list::{build_advertisers, is_ad_match};
use super::lock;
use crate::domain::ad_list::{
    build_landing_domain, count_running_days, AdFilter, Advertiser, AdvertiserFilter,
};
use crate::domain::list_page::{ItemPage, ListFilter};
use crate::domain::marketing::{
    Ad, AdDraft, Product, ProductDraft, ProductSnapshot, Technique, TechniqueDraft,
};
use crate::domain::marketing_port::MarketingRepository;
use crate::domain::port::Result;
use crate::domain::product_list::{build_product_age, sort_products, ProductFilter};

#[derive(Default)]
pub struct MemoryMarketingRepository {
    pub(super) products: Mutex<Vec<Product>>,
    pub(super) ads: Mutex<Vec<Ad>>,
    techniques: Mutex<Vec<Technique>>,
}

fn to_limit(limit: i64) -> usize {
    usize::try_from(limit).unwrap_or(0)
}

fn build_page<T: Clone>(rows: Vec<&T>, filter: &ListFilter) -> ItemPage<T> {
    let total = i64::try_from(rows.len()).unwrap_or(i64::MAX);
    let items = rows
        .into_iter()
        .skip(to_limit(filter.offset()))
        .take(to_limit(filter.per_page))
        .cloned()
        .collect();
    ItemPage { items, total }
}

#[async_trait]
impl MarketingRepository for MemoryMarketingRepository {
    async fn save_product(&self, tenant_id: Uuid, draft: &ProductDraft) -> Result<Product> {
        let product = Product {
            id: Uuid::new_v4(),
            age_days: None,
            image_key: None,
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

    async fn list_products(
        &self,
        tenant_id: Uuid,
        filter: &ProductFilter,
    ) -> Result<ItemPage<Product>> {
        let rows = lock(&self.products);
        let list = &filter.list;
        let mut matched: Vec<&Product> = rows
            .iter()
            .filter(|row| row.tenant_id == tenant_id)
            .filter(|row| list.is_source_match(&row.details.source))
            .filter(|row| {
                list.is_text_match(&[Some(&row.details.title), row.details.shop_name.as_deref()])
            })
            .filter(|row| filter.is_launch_match(row.details.launched_at))
            .filter(|row| filter.is_product_match(row))
            .collect();
        sort_products(&mut matched, filter.sort);
        let mut page = build_page(matched, list);
        let now = Utc::now();
        for product in &mut page.items {
            product.age_days = build_product_age(product.details.launched_at, now);
        }
        Ok(page)
    }

    async fn list_currencies(&self, tenant_id: Uuid, source: Option<&str>) -> Result<Vec<String>> {
        let rows = lock(&self.products);
        let codes: BTreeSet<String> = rows
            .iter()
            .filter(|row| row.tenant_id == tenant_id)
            .filter(|row| source.is_none_or(|name| name == row.details.source))
            .map(|row| row.details.currency.clone())
            .collect();
        Ok(codes.into_iter().collect())
    }

    async fn list_snapshots(&self, tenant_id: Uuid, id: Uuid) -> Result<Vec<ProductSnapshot>> {
        let product = self.find_product(tenant_id, id).await?;
        let snapshot = product.map(|row| ProductSnapshot {
            price: row.details.price,
            sold_count: row.details.sold_count,
            sales_rank: row.details.sales_rank,
            captured_at: row.updated_at,
        });
        Ok(snapshot.into_iter().collect())
    }

    async fn save_ad(&self, tenant_id: Uuid, draft: &AdDraft) -> Result<Ad> {
        let ad = Ad {
            id: Uuid::new_v4(),
            tenant_id,
            details: draft.clone(),
            landing_domain: draft.landing_url.as_deref().and_then(build_landing_domain),
            days_running: count_running_days(draft.started_at, Utc::now()),
            last_seen_at: Some(Utc::now()),
            days_since_seen: Some(0),
            shop_id: None,
            image_key: None,
            days_since_found: Some(0),
            version_count: 1,
            live_count: 1,
            created_at: Utc::now(),
        };
        lock(&self.ads).push(ad.clone());
        Ok(ad)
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
        let cards = group_versions(owned.filter(|row| is_ad_match(row, filter)));
        let matched = cards
            .iter()
            .filter(|row| is_age_match(row, filter))
            .collect();
        Ok(build_page(matched, &filter.list))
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
        let owned = rows.iter().filter(|row| row.tenant_id == tenant_id);
        let cards = group_versions(owned);
        let advertisers = build_advertisers(cards.iter());
        let matched: Vec<&Advertiser> = advertisers
            .iter()
            .filter(|row| {
                filter
                    .list
                    .is_text_match(&[Some(&row.brand), row.landing_domain.as_deref()])
            })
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
}
