use std::collections::HashSet;
use std::sync::Arc;

use axum::extract::{Query, State};
use axum::Json;
use chrono::{DateTime, Utc};
use kilat_core::domain::ad_fit::AdFit;
use kilat_core::domain::ad_list::{AdFilter, AdSort, Advertiser, AdvertiserFilter};
use kilat_core::domain::brand_follow::{validate_brand_name, BrandFollows, BrandScope};
use kilat_core::domain::brand_news::{is_new, NewsState};
use kilat_core::domain::brand_taste::BrandTaste;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::marketing::Ad;
use kilat_core::domain::rival_page::{build_rival_ads, RivalAds};
use kilat_core::domain::week_change::PriceDrop;
use serde::Serialize;
use uuid::Uuid;

use super::brand_ads::{build_first_page, load_taste};
use super::brand_follows::BrandRequest;
use super::brand_week::Looks;
use crate::http::access::CatalogReader;
use crate::http::error::ApiResult;
use crate::http::AppState;

const MAX_PAGES: i64 = 5;

#[derive(Serialize, utoipa::ToSchema)]
pub struct RivalLook {
    pub state: NewsState,
    pub looked_at: Option<DateTime<Utc>>,
    pub failed_since: Option<DateTime<Utc>>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct RivalShop {
    pub id: Uuid,
    pub drop_count: usize,
    pub since: i64,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct RivalPage {
    pub brand: String,
    pub is_followed: bool,
    pub look: RivalLook,
    pub landing_domain: Option<String>,
    pub shop: Option<RivalShop>,
    pub total: i64,
    pub has_all_ads: bool,
    pub ads: RivalAds,
}

struct FoundAds {
    items: Vec<Ad>,
    total: i64,
}

async fn load_ad_pages(
    state: &AppState,
    catalog_id: Uuid,
    (name, sort, is_wanted): (&str, AdSort, fn(&Ad) -> bool),
) -> Result<FoundAds, DomainError> {
    let mut filter = AdFilter {
        sort,
        fit: Some(AdFit::build_brands(&[name.to_string()])),
        ..AdFilter::build_default(build_first_page())
    };
    let repository = &state.marketing.repository;
    let first = repository.list_ads(catalog_id, &filter).await?;
    let mut found = FoundAds {
        items: first.items,
        total: first.total,
    };
    let last = (found.total - 1).div_euclid(filter.list.per_page) + 1;
    for page in 2..=last.min(MAX_PAGES) {
        if !found.items.last().is_some_and(is_wanted) {
            break;
        }
        filter.list.page = page;
        let mut more = repository.list_ads(catalog_id, &filter).await?;
        found.items.append(&mut more.items);
    }
    Ok(found)
}

async fn load_all_ads(
    state: &AppState,
    catalog_id: Uuid,
    name: &str,
) -> Result<FoundAds, DomainError> {
    let mut found = load_ad_pages(state, catalog_id, (name, AdSort::Running, |_| true)).await?;
    if i64::try_from(found.items.len()).is_ok_and(|count| count >= found.total) {
        return Ok(found);
    }
    let is_fresh = |ad: &Ad| is_new(ad, Utc::now());
    let newest = load_ad_pages(state, catalog_id, (name, AdSort::Newest, is_fresh)).await?;
    let known: HashSet<Uuid> = found.items.iter().map(|ad| ad.id).collect();
    let new = newest.items.into_iter().filter(is_fresh);
    found.items.extend(new.filter(|ad| !known.contains(&ad.id)));
    Ok(found)
}

async fn find_advertiser(
    state: &AppState,
    catalog_id: Uuid,
    name: &str,
) -> Result<Option<Advertiser>, DomainError> {
    let scope = BrandScope::Only(BrandFollows {
        shop_ids: Vec::new(),
        names: vec![name.to_string()],
    });
    let filter = AdvertiserFilter {
        scope,
        ..AdvertiserFilter::build_default(build_first_page())
    };
    let repository = &state.marketing.repository;
    let page = repository.list_advertisers(catalog_id, &filter).await?;
    Ok(page.items.into_iter().next())
}

async fn find_shop_part(
    state: &AppState,
    shop_id: Option<Uuid>,
    now: DateTime<Utc>,
) -> Result<Option<RivalShop>, DomainError> {
    let Some(id) = shop_id else {
        return Ok(None);
    };
    let drops = state.marketing.shops.list_price_drops(&[id], now).await?;
    let drop: Option<PriceDrop> = drops.into_iter().next();
    Ok(Some(RivalShop {
        id,
        drop_count: drop.as_ref().map_or(0, |drop| drop.count),
        since: drop.map_or(now, |drop| drop.since).timestamp(),
    }))
}

fn build_look(looks: &Looks, name: &str, has_news: bool) -> RivalLook {
    let times = looks.read_name_times(name);
    let state = match times.find_state() {
        NewsState::Quiet | NewsState::Waiting if has_news => NewsState::New,
        state => state,
    };
    RivalLook {
        state,
        looked_at: times.looked_at,
        failed_since: times.failed_since,
    }
}

fn list_shown_ads(ads: Vec<Ad>, taste: &BrandTaste) -> Vec<Ad> {
    let is_hidden = |ad: &Ad| taste.hidden.iter().any(|row| row.ad_id == ad.id);
    ads.into_iter().filter(|ad| !is_hidden(ad)).collect()
}

#[utoipa::path(get, path = "/api/v1/brands/page", tag = "Brand",
    security(("api_key" = [])), params(BrandRequest),
    responses((status = 200, body = RivalPage,
        description = "What is new at one brand, its ads that run long, and how its ads start"),
              (status = 404, description = "kilat has no ad of this brand")))]
pub async fn find_rival_page(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
    Query(query): Query<BrandRequest>,
) -> ApiResult<Json<RivalPage>> {
    let name = validate_brand_name(&query.brand)?;
    let catalog_id = reader.catalog_id();
    let taste = load_taste(&state, reader.0).await?;
    let (found, advertiser, looks) = tokio::try_join!(
        load_all_ads(&state, catalog_id, &name),
        find_advertiser(&state, catalog_id, &name),
        Looks::load(&state, &reader),
    )?;
    let is_followed = taste.is_rival(&name);
    if found.total == 0 && !is_followed {
        let message = "kilat has no ad of this brand yet.".to_string();
        return Err(DomainError::NotFound(message).into());
    }
    let now = Utc::now();
    let shop_id = advertiser.as_ref().and_then(|row| row.shop_id);
    let has_all_ads = i64::try_from(found.items.len()).is_ok_and(|count| count >= found.total);
    let ads = build_rival_ads(&list_shown_ads(found.items, &taste), &taste, now);
    Ok(Json(RivalPage {
        is_followed,
        look: build_look(&looks, &name, ads.new.count > 0),
        shop: find_shop_part(&state, shop_id, now).await?,
        landing_domain: advertiser
            .as_ref()
            .and_then(|row| row.landing_domain.clone()),
        brand: advertiser.map_or(name, |row| row.brand),
        total: found.total,
        has_all_ads,
        ads,
    }))
}
