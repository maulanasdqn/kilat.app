use std::sync::Arc;

use axum::extract::State;
use axum::Json;
use chrono::{DateTime, Utc};
use kilat_core::domain::ad_fit::AdFit;
use kilat_core::domain::ad_list::{AdFilter, AdSort};
use kilat_core::domain::brand_index::format_name_key;
use kilat_core::domain::brand_news::{
    build_brand_news, build_product_news, count_live_ads, find_proven_ad, BrandNews, LookTimes,
    NewsState,
};
use kilat_core::domain::brand_taste::{BrandTaste, FittingAd};
use kilat_core::domain::daily_search::WatchedBrand;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::marketing::Ad;
use kilat_core::domain::source_search::SourceSearch;
use serde::Serialize;
use uuid::Uuid;

use super::brand_ads::{build_first_page, load_ads, load_taste};
use super::plan_end::has_open_ads;
use crate::http::access::{CatalogReader, WorkspaceMember};
use crate::http::error::ApiResult;
use crate::http::AppState;

const MAX_BRANDS: usize = 3;
const MAX_ADS: usize = 3;

#[derive(Serialize, utoipa::ToSchema)]
pub struct BrandsWeek {
    pub looked_at: Option<DateTime<Utc>>,
    pub rows: Vec<BrandNews>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct ProductsWeek {
    pub looked_at: Option<DateTime<Utc>>,
    pub product_type: Option<String>,
    pub total: usize,
    pub items: Vec<FittingAd>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct WeekView {
    pub is_looking: bool,
    pub failed_since: Option<DateTime<Utc>>,
    pub brands: BrandsWeek,
    pub products: ProductsWeek,
    pub has_open_ads: bool,
}

pub struct Looks {
    is_starting: bool,
    watched: WatchedBrand,
    searches: Vec<SourceSearch>,
    now: DateTime<Utc>,
}

impl Looks {
    pub async fn load(state: &AppState, reader: &CatalogReader) -> Result<Self, DomainError> {
        let marketing = &state.marketing;
        let (now, workspace_id) = (Utc::now(), reader.0.workspace_id);
        let (watched, profile) = tokio::try_join!(
            marketing.brands.find_watched(workspace_id),
            marketing.brands.find_brand(workspace_id),
        )?;
        let mut topics = watched.list_follow_topics();
        topics.extend(watched.list_product_topics());
        let searches = &marketing.brand_state.searches;
        let found = searches.list_searches(reader.catalog_id(), &topics).await?;
        Ok(Self {
            is_starting: profile.is_back(now) && !topics.is_empty(),
            watched,
            searches: found,
            now,
        })
    }

    fn read_times(&self, is_wanted: impl Fn(&SourceSearch) -> bool) -> LookTimes {
        let wanted = self.searches.iter().filter(|search| is_wanted(search));
        let wanted: Vec<SourceSearch> = wanted.cloned().collect();
        let times = LookTimes::build(&wanted, self.now);
        LookTimes {
            is_running: times.is_running || self.is_starting,
            ..times
        }
    }

    pub fn read_name_times(&self, name: &str) -> LookTimes {
        let topics = self.watched.list_name_topics(name);
        self.read_times(|search| topics.contains(&search.topic))
    }
}

async fn load_brand_ads(
    state: &AppState,
    catalog_id: Uuid,
    brand: &str,
) -> Result<Vec<Ad>, DomainError> {
    let filter = AdFilter {
        sort: AdSort::Running,
        fit: Some(AdFit::build_brands(&[brand.to_string()])),
        ..AdFilter::build_default(build_first_page())
    };
    let repository = &state.marketing.repository;
    let page = repository.list_ads(catalog_id, &filter).await?;
    Ok(page.items)
}

async fn load_brand_rows(
    state: &AppState,
    catalog_id: Uuid,
    (taste, looks): (&BrandTaste, &Looks),
) -> ApiResult<Vec<BrandNews>> {
    let brands = AdFit::build_brands(&taste.rivals);
    let ads = load_ads(state, catalog_id, (AdSort::Newest, brands, Vec::new())).await?;
    let mut rows = build_brand_news(ads, taste, looks.now);
    for name in &looks.watched.follows {
        let key = format_name_key(name);
        if rows.iter().any(|row| format_name_key(&row.brand) == key) {
            continue;
        }
        rows.push(BrandNews {
            brand: name.trim().to_string(),
            state: looks.read_name_times(name).find_state(),
            ad_count: 0,
            live_count: 0,
            ad: None,
        });
    }
    rows.truncate(MAX_BRANDS);
    for row in rows.iter_mut().filter(|row| row.state != NewsState::New) {
        let ads = load_brand_ads(state, catalog_id, &row.brand).await?;
        row.live_count = count_live_ads(&ads);
        row.ad = find_proven_ad(ads);
    }
    Ok(rows)
}

pub async fn load_new_brands(state: &AppState, reader: CatalogReader) -> ApiResult<Vec<BrandNews>> {
    let taste = load_taste(state, reader.0).await?;
    load_rival_news(state, reader.catalog_id(), &taste).await
}

pub async fn load_rival_news(
    state: &AppState,
    catalog_id: Uuid,
    taste: &BrandTaste,
) -> ApiResult<Vec<BrandNews>> {
    let brands = AdFit::build_brands(&taste.rivals);
    let newest = (AdSort::Newest, brands, Vec::new());
    let ads = load_ads(state, catalog_id, newest).await?;
    Ok(build_brand_news(ads, taste, Utc::now()))
}

async fn load_products(
    state: &AppState,
    catalog_id: Uuid,
    (taste, looks): (&BrandTaste, &Looks),
) -> ApiResult<ProductsWeek> {
    let types = AdFit::build_types(&taste.matcher);
    let near = taste.countries.clone();
    let ads = load_ads(state, catalog_id, (AdSort::Newest, types, near)).await?;
    let mut items = build_product_news(ads, taste, looks.now);
    let total = items.len();
    items.truncate(MAX_ADS);
    let product_types = &looks.watched.product_types;
    Ok(ProductsWeek {
        looked_at: looks.read_times(|search| !search.topic.is_name).looked_at,
        product_type: (product_types.len() == 1).then(|| product_types[0].clone()),
        total,
        items,
    })
}

#[utoipa::path(get, path = "/api/v1/brand/week", tag = "Brand", security(("api_key" = [])),
    responses((status = 200, body = WeekView,
        description = "The new ads of the last 7 days, and the time of the last look")))]
pub async fn find_brand_week(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<WeekView>> {
    let has_open_ads = has_open_ads(&state, &member).await?;
    let reader = CatalogReader(member.build_reader()?);
    let catalog_id = reader.catalog_id();
    let taste = load_taste(&state, reader.0).await?;
    let looks = Looks::load(&state, &reader).await?;
    let place = (&taste, &looks);
    let (mut rows, mut products) = tokio::try_join!(
        load_brand_rows(&state, catalog_id, place),
        load_products(&state, catalog_id, place),
    )?;
    if !has_open_ads {
        for row in &mut rows {
            row.ad = None;
        }
        products.items.clear();
    }
    let all = looks.read_times(|_| true);
    Ok(Json(WeekView {
        is_looking: all.is_running,
        failed_since: all.failed_since,
        brands: BrandsWeek {
            looked_at: looks.read_times(|search| search.topic.is_name).looked_at,
            rows,
        },
        products,
        has_open_ads,
    }))
}
