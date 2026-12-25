use std::cmp::Reverse;
use std::sync::Arc;

use axum::extract::{Query, State};
use axum::Json;
use chrono::Utc;
use kilat_core::domain::brand_profile::format_short_text;
use kilat_core::domain::brand_subject::BrandSubject;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::key_words::{count_key_matches, list_key_words};
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::marketing::Product;
use kilat_core::domain::post::{PostProduct, MAX_IDEA};
use kilat_core::domain::product_type::find_types;
use kilat_core::domain::shop::{Shop, ShopReader};
use kilat_core::domain::source_search::{SearchState, PERSON_PRIORITY};
use kilat_sources::collect::CollectRequest;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::product_choices::load_shop_items;
use super::shop_tracking::build_shop_request;
use super::source_start::{start_source, SearchStart};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const OWN_PRODUCTS: i64 = 2_000;
const SHOWN_PRODUCTS: usize = 20;
pub const PRODUCT_EMPTY: &str = "Add one picture and one sentence about your product.";
const TITLE_WEIGHT: usize = 2;

#[derive(Deserialize, utoipa::IntoParams)]
pub struct OwnProductQuery {
    pub ad_id: Option<Uuid>,
    pub text: Option<String>,
    pub product_id: Option<Uuid>,
}

#[derive(Default, Serialize, utoipa::ToSchema)]
pub struct OwnProducts {
    pub is_reading: bool,
    pub products: Vec<PostProduct>,
    pub count: usize,
    pub subject: BrandSubject,
}

pub fn build_post_product(product: &Product) -> PostProduct {
    let details = &product.details;
    PostProduct {
        id: Some(product.id),
        title: details.title.clone(),
        price: details.price,
        currency: details.currency.clone(),
        description: details.description.clone().unwrap_or_default(),
        image_url: details.image_url.clone(),
        image_key: product.image_key.clone().filter(|key| !key.is_empty()),
        photos: Vec::new(),
        link: Some(details.source_url.clone()),
        choices: None,
        price_read_at: Some(product.updated_at),
    }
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

pub async fn is_shop_running(
    state: &AppState,
    reader: ShopReader,
    domain: &str,
) -> Result<bool, DomainError> {
    let topic = build_shop_request(domain.to_string()).build_topic();
    let searches = &state.marketing.brand_state.searches;
    let found = searches.find_search(reader.catalog_id, &topic).await?;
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

pub async fn load_own_products(state: &AppState, reader: ShopReader) -> ApiResult<OwnProducts> {
    let marketing = &state.marketing;
    let profile = marketing.brands.find_brand(reader.workspace_id).await?;
    let subject = profile.subject.build_shown(&profile.details);
    let Some(website) = profile.details.website else {
        return Ok(OwnProducts {
            subject,
            ..OwnProducts::default()
        });
    };
    let shops = &marketing.shops;
    let Some(shop) = shops.find_shop_domain(reader.catalog_id, &website).await? else {
        let has_shop = !profile.details.is_service;
        return Ok(OwnProducts {
            is_reading: has_shop && start_shop_read(state, reader, &website).await?,
            subject,
            ..OwnProducts::default()
        });
    };
    let items = list_shop_items(state, &shop).await?;
    let is_reading = items.is_empty() && is_shop_running(state, reader, &website).await?;
    Ok(OwnProducts {
        is_reading,
        count: items.len(),
        products: items.iter().map(build_post_product).collect(),
        subject,
    })
}

fn count_fit(product: &PostProduct, types: &[String], words: &[String]) -> usize {
    let count_types = |text: &str| {
        let found = find_types(text);
        let shared = types.iter().filter(|name| found.contains(&name.as_str()));
        shared.count()
    };
    let in_title = if types.is_empty() {
        0
    } else {
        count_types(&product.title)
    };
    let in_text = if types.is_empty() {
        0
    } else {
        count_types(&product.description)
    };
    let shared = count_key_matches(&product.title, words);
    (in_title + shared) * TITLE_WEIGHT + in_text
}

pub fn sort_products(products: &mut [PostProduct], (types, text): (&[String], &str)) {
    let text_types = find_types(text).into_iter().map(str::to_string);
    let types: Vec<String> = types.iter().cloned().chain(text_types).collect();
    let words = list_key_words(text);
    products.sort_by_cached_key(|product| Reverse(count_fit(product, &types, &words)));
}

impl OwnProducts {
    pub fn select_product(&mut self, id: Option<Uuid>) {
        let mut rows = self.products.iter();
        let place = rows.position(|product| id.is_some() && product.id == id);
        if let Some(place) = place {
            self.products[..=place].rotate_right(1);
        }
    }

    pub fn find_first(self) -> Result<PostProduct, DomainError> {
        let subject = self.subject.build_product();
        let found = self.products.into_iter().next().or(subject);
        found.ok_or_else(|| DomainError::InvalidInput(PRODUCT_EMPTY.to_string()))
    }
}

#[utoipa::path(get, path = "/api/v1/posts/products", tag = "Posts", security(("api_key" = [])),
    params(OwnProductQuery), responses((status = 200, body = OwnProducts)))]
pub async fn list_own_products(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Query(query): Query<OwnProductQuery>,
) -> ApiResult<Json<OwnProducts>> {
    let reader = member.build_reader()?;
    let mut own = load_own_products(&state, reader).await?;
    let repository = &state.marketing.repository;
    let ad = match query.ad_id {
        Some(id) => repository.find_ad(reader.catalog_id, id).await?,
        None => None,
    };
    let types = ad.map(|ad| ad.product_types).unwrap_or_default();
    let text = format_short_text(query.text.as_deref().unwrap_or_default(), MAX_IDEA);
    sort_products(&mut own.products, (&types, &text));
    own.select_product(query.product_id);
    own.products.truncate(SHOWN_PRODUCTS);
    Ok(Json(own))
}
