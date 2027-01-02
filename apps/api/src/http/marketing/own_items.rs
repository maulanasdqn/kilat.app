use chrono::Utc;
use kilat_core::domain::brand_subject::BrandSubject;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::marketing::Product;
use kilat_core::domain::shop::{Shop, ShopReader};
use kilat_core::domain::source_search::{SearchState, SourceSearch, PERSON_PRIORITY};
use kilat_sources::collect::CollectRequest;

use super::product_choices::load_shop_items;
use super::shop_tracking::build_shop_request;
use super::source_start::{is_source_open, start_source, SearchStart};
use crate::http::error::ApiResult;
use crate::http::AppState;

const OWN_PRODUCTS: i64 = 2_000;

#[derive(Default)]
pub struct OwnItems {
    pub is_reading: bool,
    pub items: Vec<Product>,
    pub subject: BrandSubject,
}

pub async fn start_shop_read(
    state: &AppState,
    reader: ShopReader,
    domain: &str,
) -> Result<bool, DomainError> {
    let request = CollectRequest {
        is_full: true,
        ..build_shop_request(domain.to_string())
    };
    let topic = request.build_topic();
    if !is_source_open(state, &topic.source) {
        return Ok(false);
    }
    let searches = &state.marketing.brand_state.searches;
    let now = Utc::now();
    if let Some(found) = searches.find_search(reader.catalog_id, &topic).await? {
        let is_over = !matches!(found.state, SearchState::Running | SearchState::Waiting);
        if found.is_running(now) || (is_over && !found.is_open(now, PERSON_PRIORITY)) {
            return Ok(!is_over);
        }
    }
    let start = SearchStart {
        priority: PERSON_PRIORITY,
        tries: 1,
    };
    start_source(state, reader.catalog_id, (&request, start)).await?;
    Ok(true)
}

pub async fn is_first_read(
    state: &AppState,
    reader: ShopReader,
    domain: &str,
) -> Result<bool, DomainError> {
    let topic = build_shop_request(domain.to_string()).build_topic();
    let searches = &state.marketing.brand_state.searches;
    let found = searches.find_search(reader.catalog_id, &topic).await?;
    let is_first = |search: &SourceSearch| !search.has_earlier_read();
    let found = found.filter(is_first);
    Ok(found.is_some_and(|search| search.is_running(Utc::now())))
}

async fn list_shop_items(state: &AppState, shop: &Shop) -> ApiResult<Vec<Product>> {
    let list = ListFilter {
        source: None,
        search: None,
        page: 1,
        per_page: OWN_PRODUCTS,
    };
    Ok(load_shop_items(state, shop, list).await?.items)
}

pub async fn load_own_items(state: &AppState, reader: ShopReader) -> ApiResult<OwnItems> {
    let marketing = &state.marketing;
    let profile = marketing.brands.find_brand(reader.workspace_id).await?;
    let subject = profile.subject.build_shown(&profile.details);
    let Some(website) = profile.details.website else {
        return Ok(OwnItems {
            subject,
            ..OwnItems::default()
        });
    };
    let shops = &marketing.shops;
    let Some(shop) = shops.find_shop_domain(reader.catalog_id, &website).await? else {
        let has_shop = !profile.details.is_service;
        let is_reading = has_shop && start_shop_read(state, reader, &website).await?;
        return Ok(OwnItems {
            is_reading: is_reading && is_first_read(state, reader, &website).await?,
            subject,
            ..OwnItems::default()
        });
    };
    let items = list_shop_items(state, &shop).await?;
    let is_reading = items.is_empty() && is_first_read(state, reader, &website).await?;
    Ok(OwnItems {
        is_reading,
        items,
        subject,
    })
}
