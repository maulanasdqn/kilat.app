use std::sync::Arc;

use axum::extract::{Query, State};
use axum::Json;
use chrono::Utc;
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::marketing::Product;
use kilat_core::domain::post::PostProduct;
use kilat_core::domain::product_type::find_types;
use kilat_core::domain::shop::{Shop, ShopReader};
use kilat_core::domain::shop_list::{ShopProductFilter, ShopProductSort};
use kilat_core::domain::source_search::{SearchState, PERSON_PRIORITY};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::shop_tracking::build_shop_request;
use super::source_start::{start_source, SearchStart};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const OWN_PRODUCTS: i64 = 100;
const SHORTEST_WORD: usize = 4;

#[derive(Deserialize, utoipa::IntoParams)]
pub struct OwnProductQuery {
    pub ad_id: Option<Uuid>,
}

#[derive(Default, Serialize, utoipa::ToSchema)]
pub struct OwnProducts {
    pub is_reading: bool,
    pub products: Vec<PostProduct>,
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
        link: Some(details.source_url.clone()),
    }
}

async fn start_shop_read(state: &AppState, reader: ShopReader, domain: &str) -> ApiResult<bool> {
    let request = build_shop_request(domain.to_string());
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

async fn list_shop_items(state: &AppState, shop: &Shop) -> ApiResult<Vec<Product>> {
    let filter = ShopProductFilter {
        list: ListFilter {
            source: None,
            search: None,
            page: 1,
            per_page: OWN_PRODUCTS,
        },
        sort: ShopProductSort::default(),
    };
    let shops = &state.marketing.shops;
    Ok(shops.list_shop_products(shop, &filter).await?.items)
}

pub async fn load_own_products(state: &AppState, reader: ShopReader) -> ApiResult<OwnProducts> {
    let marketing = &state.marketing;
    let profile = marketing.brands.find_brand(reader.workspace_id).await?;
    let Some(website) = profile.details.website else {
        return Ok(OwnProducts::default());
    };
    let shops = &marketing.shops;
    let Some(shop) = shops.find_shop_domain(reader.catalog_id, &website).await? else {
        return Ok(OwnProducts {
            is_reading: start_shop_read(state, reader, &website).await?,
            products: Vec::new(),
        });
    };
    let items = list_shop_items(state, &shop).await?;
    Ok(OwnProducts {
        is_reading: false,
        products: items.iter().map(build_post_product).collect(),
    })
}

fn count_shared(title: &str, types: &[String], words: &[String]) -> usize {
    let found = find_types(title);
    let shared = types.iter().filter(|name| found.contains(&name.as_str()));
    let title = title.to_lowercase();
    shared.count() + words.iter().filter(|word| title.contains(*word)).count()
}

pub fn sort_products(products: &mut [PostProduct], (types, text): (&[String], &str)) {
    let text = text.to_lowercase();
    let words = text.split(|letter: char| !letter.is_alphanumeric());
    let words: Vec<String> = words
        .filter(|word| word.chars().count() >= SHORTEST_WORD)
        .map(str::to_string)
        .collect();
    products.sort_by_key(|product| std::cmp::Reverse(count_shared(&product.title, types, &words)));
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
    if let Some(id) = query.ad_id {
        let repository = &state.marketing.repository;
        let ad = repository.find_ad(reader.catalog_id, id).await?;
        let types = ad.map(|ad| ad.product_types).unwrap_or_default();
        sort_products(&mut own.products, (&types, ""));
    }
    Ok(Json(own))
}
