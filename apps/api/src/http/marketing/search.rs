use std::sync::Arc;

use axum::extract::{Query, State};
use axum::Json;
use kilat_core::domain::ad_list::{AdFilter, Advertiser, AdvertiserFilter};
use kilat_core::domain::country::list_closed_sources;
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::marketing::{Ad, Product};
use kilat_core::domain::product_list::ProductFilter;
use kilat_core::domain::shop::ShopReader;
use kilat_core::domain::shop_list::{ShopFilter, ShopSort, ShopSummary};
use serde::{Deserialize, Serialize};

use super::questions::matches::list_matches;
use super::questions::QuestionView;
use super::{find_trimmed_text, read_countries};
use crate::http::access::CatalogReader;
use crate::http::error::ApiResult;
use crate::http::AppState;

#[path = "other_rows.rs"]
pub mod other_rows;

use self::other_rows::{find_other_products, find_other_shops};

const DEFAULT_SEARCH_ROWS: i64 = 5;
const MAX_SEARCH_ROWS: i64 = 20;

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct SearchQuery {
    pub q: Option<String>,
    pub limit: Option<i64>,
    pub country: Option<String>,
}

#[derive(Debug, Default, Serialize, utoipa::ToSchema)]
pub struct SearchResults {
    pub query: String,
    pub shops: Vec<ShopSummary>,
    pub ads: Vec<Ad>,
    pub advertisers: Vec<Advertiser>,
    pub products: Vec<Product>,
    pub questions: Vec<QuestionView>,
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
        hidden_domains: Vec::new(),
        fit: None,
    }
}

fn build_product_search(list: ListFilter, countries: &[String]) -> ProductFilter {
    ProductFilter {
        hidden_sources: list_closed_sources(countries, None),
        ..ProductFilter::build_default(list)
    }
}

fn build_ad_search(list: ListFilter, countries: &[String]) -> AdFilter {
    AdFilter {
        countries: countries.to_vec(),
        ..AdFilter::build_default(list)
    }
}

async fn find_questions(
    state: &AppState,
    reader: ShopReader,
    asked: (&str, i64),
) -> ApiResult<Vec<QuestionView>> {
    Ok(list_matches(state, reader.workspace_id, asked).await?)
}

#[utoipa::path(get, path = "/api/v1/search", tag = "Marketing", security(("api_key" = [])),
    params(SearchQuery), responses((status = 200, body = SearchResults)))]
pub async fn find_matches(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
    Query(query): Query<SearchQuery>,
) -> ApiResult<Json<SearchResults>> {
    let Some(text) = find_trimmed_text(query.q.as_ref()) else {
        return Ok(Json(SearchResults::default()));
    };
    let list = build_search_list(&text, query.limit);
    let catalog_id = reader.catalog_id();
    let marketing = &state.marketing;
    let shop_filter = build_shop_search(list.clone());
    let countries = read_countries(query.country.as_ref())?;
    let product_filter = build_product_search(list.clone(), &countries);
    let ad_filter = build_ad_search(list.clone(), &countries);
    let advertiser_filter = AdvertiserFilter {
        countries,
        ..AdvertiserFilter::build_default(list.clone())
    };
    let ad_rows = async {
        let repository = &marketing.repository;
        let ads = repository.list_ads(catalog_id, &ad_filter);
        let advertisers = repository.list_advertisers(catalog_id, &advertiser_filter);
        Ok(tokio::try_join!(ads, advertisers)?)
    };
    let (shops, (ads, advertisers), products, questions) = tokio::try_join!(
        find_other_shops(&state, reader.0, &shop_filter),
        ad_rows,
        find_other_products(&state, reader.0, &product_filter),
        find_questions(&state, reader.0, (&text, list.per_page)),
    )?;
    Ok(Json(SearchResults {
        questions,
        shops: shops.items,
        ads: ads.items,
        advertisers: advertisers.items,
        products: products.items,
        query: text,
    }))
}
