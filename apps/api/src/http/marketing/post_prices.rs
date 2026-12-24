use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use chrono::Utc;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::{Post, PostProduct, PostState};
use kilat_core::domain::post_price::{build_price_post, ProductRead};
use kilat_core::domain::shop::ShopReader;
use kilat_core::domain::source_search::PERSON_PRIORITY;
use kilat_sources::collect::{build_product_request, read_product_page};
use serde_json::Value;
use uuid::Uuid;

use super::build_missing_error;
use super::posts::{build_view, find_open_post, PostView};
use super::source_start::{start_job, SearchStart};
use super::video_words::update_video_words;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::job_wait::wait_for_job;
use crate::http::AppState;

const DAILY_READS: i64 = 100;

async fn try_read_product(
    state: &AppState,
    reader: ShopReader,
    (link, currency): (&str, &str),
) -> Result<ProductRead, DomainError> {
    let request = build_product_request(link)?;
    let key = format!(
        "price_reads:{}:{}",
        reader.workspace_id,
        Utc::now().date_naive()
    );
    let slots = &state.marketing.brand_state.searches;
    if !slots.try_take_slot(&key, DAILY_READS).await? {
        return Ok(ProductRead::Unread);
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
    let read = result.map(|result| read_product_page(&result["extracted"], currency));
    Ok(read.unwrap_or(ProductRead::Unread))
}

pub async fn read_product(
    state: &AppState,
    reader: ShopReader,
    product: &PostProduct,
) -> ProductRead {
    let Some(link) = &product.link else {
        return ProductRead::Unread;
    };
    let read = try_read_product(state, reader, (link, &product.currency)).await;
    read.unwrap_or_else(|error| {
        tracing::warn!(%error, "The price of a product was not read.");
        ProductRead::Unread
    })
}

fn is_same_product(post: &Post, product: &PostProduct) -> bool {
    post.product.link == product.link && post.product.price == product.price
}

pub async fn update_price(
    state: &AppState,
    reader: ShopReader,
    (post, can_ask): (Post, bool),
) -> Result<Post, DomainError> {
    let read = read_product(state, reader, &post.product).await;
    let posts = &state.marketing.posts.find_service()?.posts;
    let found = posts.find_post(reader.workspace_id, post.id).await?;
    let found = found.ok_or_else(|| build_missing_error("post", post.id))?;
    let is_silent = read == ProductRead::Unread && !can_ask;
    let is_new = found.state == PostState::Writing || !is_same_product(&found, &post.product);
    if is_silent || is_new {
        return Ok(found);
    }
    let found = update_video_words(state, reader.workspace_id, found).await?;
    let known = build_price_post(found, &read, Utc::now());
    posts.save_post(&known).await?;
    Ok(known)
}

#[utoipa::path(post, path = "/api/v1/posts/{id}/price", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = PostView, description = "kilat reads the price in the shop again. A sentence with an old price is a claim"),
              (status = 404, description = "Not found")))]
pub async fn read_post_price(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<PostView>> {
    let post = find_open_post(&state, &member, id).await?;
    if !post.is_price_old(Utc::now()) {
        return Ok(Json(build_view(&state, post)));
    }
    let post = update_price(&state, member.build_reader()?, (post, true)).await?;
    Ok(Json(build_view(&state, post)))
}
