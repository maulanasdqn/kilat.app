use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::State;
use axum::Json;
use chrono::Utc;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::PostProduct;
use kilat_core::domain::shop::{list_domain_forms, Shop, ShopReader};
use kilat_core::domain::source_search::PERSON_PRIORITY;
use kilat_sources::collect::{
    build_product_request, find_product_handle, read_new_product, validate_shop_domain, NewProduct,
};
use serde::Deserialize;
use serde_json::Value;

use super::post_products::{build_post_product, load_own_products};
use super::product_choices::find_own_shop;
use super::source_start::{start_job, SearchStart};
use crate::add_request_schema;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::job_wait::wait_for_job;
use crate::http::AppState;
use zod_rs::prelude::*;

const DAILY_READS: i64 = 100;
const SHOP_MISSING: &str = "kilat did not read your shop yet. Try again in a minute.";
const PRODUCT_MISSING: &str =
    "This link shows no product. Open the product in your shop, and copy its link.";
const GONE: &str = "Your shop does not show this product. Compare the link with your shop.";
const UNREAD: &str = "kilat could not read this product. Try again in a minute.";

#[derive(Deserialize, utoipa::ToSchema, ZodSchema)]
pub struct ProductLink {
    #[zod(max_length(16384))]
    pub link: String,
}

add_request_schema!(ProductLink);

pub async fn load_product_page(
    state: &AppState,
    reader: ShopReader,
    link: &str,
) -> Result<Option<Value>, DomainError> {
    let request = build_product_request(link)?;
    let key = format!(
        "price_reads:{}:{}",
        reader.workspace_id,
        Utc::now().date_naive()
    );
    let slots = &state.marketing.brand_state.searches;
    if !slots.try_take_slot(&key, DAILY_READS).await? {
        return Ok(None);
    }
    let start = SearchStart {
        priority: PERSON_PRIORITY,
        tries: 1,
    };
    let job = start_job(state, reader.catalog_id, (&request, start)).await?;
    let timeout = state.marketing.posts.price_timeout;
    let finished = wait_for_job(state, job.id, timeout).await?;
    let result = finished.and_then(|job| job.result);
    let result = result.filter(|result| result["blocked"] != Value::Bool(true));
    Ok(result.map(|result| result["extracted"].clone()))
}

fn build_problem(text: &str) -> DomainError {
    DomainError::InvalidInput(text.to_string())
}

fn validate_link(link: &str, (shop, website): (&Shop, &str)) -> Result<String, DomainError> {
    let known = [website, &shop.details.domain].map(list_domain_forms);
    let domain = validate_shop_domain(link).ok();
    let is_own = domain.is_some_and(|domain| known.iter().flatten().any(|form| *form == domain));
    if !is_own {
        return Err(DomainError::InvalidInput(format!(
            "This link is not from {website}. Paste the link of a product in your shop."
        )));
    }
    let handle = find_product_handle(link).ok_or_else(|| build_problem(PRODUCT_MISSING))?;
    Ok(handle.to_string())
}

async fn find_known_product(
    state: &AppState,
    reader: ShopReader,
    handle: &str,
) -> ApiResult<Option<PostProduct>> {
    let own = load_own_products(state, reader).await?;
    let mut rows = own.products.into_iter();
    Ok(rows.find(|row| row.link.as_deref().and_then(find_product_handle) == Some(handle)))
}

#[utoipa::path(post, path = "/api/v1/posts/products/link", tag = "Posts", security(("api_key" = [])),
    request_body = ProductLink,
    responses((status = 200, body = PostProduct, description = "kilat read the product and saved it"),
              (status = 400, description = "The link is not a product of the own shop, or kilat could not read it")))]
pub async fn save_product_link(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<ProductLink>,
) -> ApiResult<Json<PostProduct>> {
    let reader = member.build_reader()?;
    let found = find_own_shop(&state, reader).await?;
    let (shop, website) = found.ok_or_else(|| build_problem(SHOP_MISSING))?;
    let handle = validate_link(body.link.trim(), (&shop, &website))?;
    if let Some(known) = find_known_product(&state, reader, &handle).await? {
        return Ok(Json(known));
    }
    let page = load_product_page(&state, reader, body.link.trim()).await?;
    let read = page.map_or(NewProduct::Unread, |page| {
        read_new_product(&page, &shop.details)
    });
    let draft = match read {
        NewProduct::Found(draft) => draft,
        NewProduct::Gone => return Err(build_problem(GONE).into()),
        NewProduct::Unread => return Err(build_problem(UNREAD).into()),
    };
    let shops = &state.marketing.shops;
    let saved = shops.save_shop_product(&shop, &draft).await?;
    Ok(Json(build_post_product(&saved)))
}
