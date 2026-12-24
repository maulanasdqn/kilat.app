use std::sync::Arc;

use axum::extract::{Query, State};
use axum::Json;
use kilat_core::domain::ad_list::{
    AdFilter, AdMedia, AdSort, Advertiser, AdvertiserFilter, AdvertiserSort,
};
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::marketing::{Ad, Product};
use kilat_core::domain::product_list::ProductFilter;
use kilat_core::domain::shop_list::{ShopFilter, ShopSort, ShopSummary};
use serde::{Deserialize, Serialize};

use super::find_trimmed_text;
use crate::http::auth::AuthenticatedTenant;
use crate::http::error::ApiResult;
use crate::http::AppState;

const DEFAULT_SEARCH_ROWS: i64 = 5;
const MAX_SEARCH_ROWS: i64 = 20;

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct SearchQuery {
    pub q: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Debug, Default, Serialize, utoipa::ToSchema)]
pub struct SearchResults {
    pub query: String,
    pub shops: Vec<ShopSummary>,
    pub ads: Vec<Ad>,
    pub advertisers: Vec<Advertiser>,
    pub products: Vec<Product>,
}

fn build_search_list(text: &str, limit: Option<i64>) -> ListFilter {
    ListFilter {
        source: None,
        search: Some(text.to_string()),
        page: 1,
        per_page: limit
            .unwrap_or(DEFAULT_SEARCH_ROWS)
            .clamp(1, MAX_SEARCH_ROWS),
    }
}

fn build_shop_search(list: ListFilter) -> ShopFilter {
    ShopFilter {
        list,
        country: None,
        sort: ShopSort::default(),
        niche: None,
        opened_after: None,
        is_tracked_only: false,
    }
}

fn build_ad_search(list: ListFilter) -> AdFilter {
    AdFilter {
        list,
        sort: AdSort::default(),
        media: AdMedia::default(),
        domain: None,
    }
}

fn build_advertiser_search(list: ListFilter) -> AdvertiserFilter {
    AdvertiserFilter {
        list,
        sort: AdvertiserSort::default(),
    }
}

#[utoipa::path(get, path = "/api/v1/search", tag = "Marketing", security(("api_key" = [])),
    params(SearchQuery), responses((status = 200, body = SearchResults)))]
pub async fn find_matches(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    Query(query): Query<SearchQuery>,
) -> ApiResult<Json<SearchResults>> {
    let Some(text) = find_trimmed_text(query.q.as_ref()) else {
        return Ok(Json(SearchResults::default()));
    };
    let list = build_search_list(&text, query.limit);
    let tenant_id = tenant.0.id;
    let marketing = &state.marketing;
    let shop_filter = build_shop_search(list.clone());
    let product_filter = ProductFilter::build_default(list.clone());
    let ad_filter = build_ad_search(list.clone());
    let advertiser_filter = build_advertiser_search(list);
    let (shops, ads, advertisers, products) = tokio::try_join!(
        marketing.shops.list_shops(tenant_id, &shop_filter),
        marketing.repository.list_ads(tenant_id, &ad_filter),
        marketing
            .repository
            .list_advertisers(tenant_id, &advertiser_filter),
        marketing
            .repository
            .list_products(tenant_id, &product_filter),
    )?;
    Ok(Json(SearchResults {
        query: text,
        shops: shops.items,
        ads: ads.items,
        advertisers: advertisers.items,
        products: products.items,
    }))
}
