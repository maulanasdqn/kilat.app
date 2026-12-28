use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use chrono::Utc;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::{Post, PostProduct, PostState};
use kilat_core::domain::post_price::ProductRead;
use kilat_core::domain::post_stock::build_shop_post;
use kilat_core::domain::shop::ShopReader;
use kilat_sources::collect::read_product_page;
use uuid::Uuid;

use super::build_missing_error;
use super::posts::{build_view, find_open_post, PostView};
use super::product_links::load_product_page;
use super::video_words::update_video_words;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

#[path = "stock_stops.rs"]
pub mod stock_stops;

async fn try_read_product(
    state: &AppState,
    reader: ShopReader,
    (link, currency): (&str, &str),
) -> Result<ProductRead, DomainError> {
    let page = load_product_page(state, reader, link).await?;
    let read = page.map(|page| read_product_page(&page, currency));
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
    let read = read.unwrap_or_else(|error| {
        tracing::warn!(%error, "The price of a product was not read.");
        ProductRead::Unread
    });
    save_read_stock(state, reader, (product, &read)).await;
    read
}

async fn save_read_stock(
    state: &AppState,
    reader: ShopReader,
    (product, read): (&PostProduct, &ProductRead),
) {
    let (Some(id), ProductRead::Found { stock, .. }) = (product.id, read) else {
        return;
    };
    let shops = &state.marketing.shops;
    let saved = shops.save_sold_out((reader.catalog_id, id), stock.is_sold_out);
    if let Err(error) = saved.await {
        tracing::error!(%id, %error, "The stock of a product was not saved.");
    }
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
    let known = build_shop_post(found, &read, Utc::now());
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
