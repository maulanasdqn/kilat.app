use std::sync::Arc;

use axum::extract::{Query, State};
use axum::Json;
use kilat_core::domain::list_page::{ItemPage, ListFilter};
use kilat_core::domain::marketing::Product;
use kilat_core::domain::post::PostProduct;
use kilat_core::domain::shop::{Shop, ShopReader};
use kilat_core::domain::shop_list::{ShopProductFilter, ShopProductSort};
use serde::{Deserialize, Serialize};

use super::own_items::start_shop_read;
use super::post_products::build_post_product;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const PAGE_PRODUCTS: i64 = 30;
const FIRST_READ: i64 = 250;

#[derive(Deserialize, utoipa::IntoParams)]
pub struct ProductChoiceQuery {
    pub q: Option<String>,
    pub page: Option<i64>,
}

#[derive(Default, Serialize, utoipa::ToSchema)]
pub struct ProductChoices {
    pub products: Vec<PostProduct>,
    pub total: i64,
    pub count: i64,
    pub shop_count: i64,
    pub website: String,
}

pub async fn load_shop_items(
    state: &AppState,
    shop: &Shop,
    list: ListFilter,
) -> ApiResult<ItemPage<Product>> {
    let filter = ShopProductFilter {
        list,
        sort: ShopProductSort::Open,
        since: None,
        has_all_colors: true,
    };
    let shops = &state.marketing.shops;
    Ok(shops.list_shop_products(shop, &filter).await?)
}

async fn count_products(state: &AppState, shop: &Shop) -> ApiResult<i64> {
    let list = ListFilter {
        source: None,
        search: None,
        page: 1,
        per_page: 1,
    };
    Ok(load_shop_items(state, shop, list).await?.total)
}

async fn start_full_read(state: &AppState, reader: ShopReader, (shop, count): (&Shop, i64)) {
    let shop_count = shop.details.product_count.unwrap_or_default();
    if count > FIRST_READ || shop_count <= FIRST_READ {
        return;
    }
    if let Err(error) = start_shop_read(state, reader, &shop.details.domain).await {
        tracing::warn!(%error, "The read of all products did not start.");
    }
}

pub async fn find_own_shop(
    state: &AppState,
    reader: ShopReader,
) -> ApiResult<Option<(Shop, String)>> {
    let marketing = &state.marketing;
    let profile = marketing.brands.find_brand(reader.workspace_id).await?;
    let Some(website) = profile.details.website else {
        return Ok(None);
    };
    let shops = &marketing.shops;
    let shop = shops.find_shop_domain(reader.catalog_id, &website).await?;
    Ok(shop.map(|shop| (shop, website)))
}

#[utoipa::path(get, path = "/api/v1/posts/products/list", tag = "Posts", security(("api_key" = [])),
    params(ProductChoiceQuery),
    responses((status = 200, body = ProductChoices, description = "The products of the own shop, the best sellers first")))]
pub async fn list_product_choices(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Query(query): Query<ProductChoiceQuery>,
) -> ApiResult<Json<ProductChoices>> {
    let reader = member.build_reader()?;
    let Some((shop, website)) = find_own_shop(&state, reader).await? else {
        return Ok(Json(ProductChoices::default()));
    };
    let list = ListFilter {
        source: None,
        search: query.q,
        page: query.page.unwrap_or(1),
        per_page: PAGE_PRODUCTS,
    };
    let page = load_shop_items(&state, &shop, list).await?;
    let count = count_products(&state, &shop).await?;
    start_full_read(&state, reader, (&shop, count)).await;
    let shop_count = shop.details.product_count.unwrap_or_default();
    Ok(Json(ProductChoices {
        products: page.items.iter().map(build_post_product).collect(),
        total: page.total,
        count,
        shop_count: shop_count.max(count),
        website,
    }))
}
