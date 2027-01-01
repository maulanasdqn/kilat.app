use crate::http::valid_json::ValidJson;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Path, State};
use axum::Json;
use chrono::Utc;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::{Post, PostProduct, PostState};
use kilat_core::domain::shop::ShopReader;
use serde::Deserialize;
use tokio::time::Instant;
use uuid::Uuid;

use super::boards::added_ads::find_open_ad;
use super::own_items::is_first_read;
use super::post_checks::find_own_post;
use super::post_create::build_own_product;
use super::post_create::post_writing::{start_writing, take_work_uses};
use super::post_prices::read_product;
use super::post_products::{load_own_products, sort_products};
use super::post_source::save_product_image;
use super::post_subject::{find_first_product, save_own_subject};
use super::posts::{build_view, PostView};
use crate::add_body_rules;
use crate::http::access::WorkspaceMember;
use crate::http::body_rules::build_link_rule;
use crate::http::body_rules::build_long_rule;
use crate::http::error::ApiResult;
use crate::http::AppState;
use zod_rs::prelude::*;

const WAIT_LIMIT: Duration = Duration::from_secs(150);
const POLL_DELAY: Duration = Duration::from_secs(1);
const PRODUCT_KNOWN: &str = "This post has a product already.";

#[derive(Deserialize, utoipa::ToSchema)]
pub struct ProductRequest {
    pub product_text: String,
    pub image_key: Option<String>,
    #[serde(default)]
    pub has_no_price: bool,
}

add_body_rules! {
    ProductRequest => object().field("product_text", build_long_rule()).optional_field("image_key", build_link_rule()).optional_field("has_no_price", boolean());
}

async fn load_ad_types(
    state: &AppState,
    reader: ShopReader,
    ad_id: Option<Uuid>,
) -> Result<Vec<String>, DomainError> {
    let Some(id) = ad_id else {
        return Ok(Vec::new());
    };
    let ad = find_open_ad(state, reader, id).await?;
    Ok(ad.map(|ad| ad.product_types).unwrap_or_default())
}

async fn is_read_running(state: &AppState, reader: ShopReader) -> Result<bool, DomainError> {
    let brands = &state.marketing.brands;
    let details = brands.find_brand(reader.workspace_id).await?.details;
    match details.website {
        Some(website) => is_first_read(state, reader, &website).await,
        None => Ok(false),
    }
}

async fn wait_for_product(
    state: &AppState,
    reader: ShopReader,
    post: &Post,
) -> Result<PostProduct, DomainError> {
    let types = load_ad_types(state, reader, post.ad_id).await?;
    let idea = post.idea.as_deref().unwrap_or_default();
    let deadline = Instant::now() + WAIT_LIMIT;
    loop {
        let is_running = is_read_running(state, reader).await?;
        let own = load_own_products(state, reader).await;
        let mut own = own.map_err(|error| error.0)?;
        if !(own.is_reading || is_running) || Instant::now() >= deadline {
            sort_products(&mut own.products, (&types, idea));
            return find_first_product(state, reader.workspace_id, (own, None)).await;
        }
        tokio::time::sleep(POLL_DELAY).await;
    }
}

fn find_late_theme(post: &Post, product: &PostProduct) -> Option<String> {
    let format = |product: &PostProduct| post.angle.map(|angle| angle.format_theme(product));
    if post.theme.is_some() && post.theme == format(&post.product) {
        return format(product);
    }
    post.theme.clone()
}

async fn load_late_product(
    state: &AppState,
    reader: ShopReader,
    post: &Post,
) -> Result<Post, DomainError> {
    let product = wait_for_product(state, reader, post).await?;
    let known = Post {
        theme: find_late_theme(post, &product),
        product,
        started_at: Utc::now(),
        ..post.clone()
    };
    let posts = &state.marketing.posts.find_service()?.posts;
    posts.save_post(&known).await?;
    Ok(known)
}

#[utoipa::path(post, path = "/api/v1/posts/{id}/product", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")), request_body = ProductRequest,
    responses((status = 200, body = PostView, description = "kilat writes the post with this product"),
              (status = 400, description = "The picture or the sentence is missing"),
              (status = 409, description = "The post has a product, or kilat writes it now")))]
pub async fn save_post_product(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(body): ValidJson<ProductRequest>,
) -> ApiResult<Json<PostView>> {
    let post = find_own_post(&state, &member, id).await?;
    if post.state != PostState::Failed || post.product.is_known() {
        return Err(DomainError::AlreadyExists(PRODUCT_KNOWN.to_string()).into());
    }
    let product = build_own_product(&body.product_text, body.image_key.as_ref())?;
    let reader = member.build_reader()?;
    let product = save_own_subject(&state, reader, (product, body.has_no_price)).await?;
    let kind = (post.article.is_some(), post.must_get_cards());
    let uses = take_work_uses(&state, &member, kind).await?;
    let service = state.marketing.posts.find_service()?;
    let started = service.start_write(Post { product, ..post }, 0).await?;
    start_writing(&state, reader, (started.clone(), None, uses));
    Ok(Json(build_view(&state, started)))
}

pub async fn load_product_read(
    state: &AppState,
    reader: ShopReader,
    post: Post,
) -> Result<Post, DomainError> {
    let mut post = if post.product.is_known() {
        post
    } else {
        load_late_product(state, reader, &post).await?
    };
    save_product_image(state, &mut post.product).await;
    if post.words.is_empty() && post.product.link.is_some() {
        let was_open = !post.product.stock.is_sold_out;
        let read = read_product(state, reader, &post.product).await;
        post.product = post.product.build_read(&read, Utc::now());
        if was_open && post.product.stock.is_sold_out {
            return Ok(post.build_stock_question());
        }
    }
    Ok(post)
}
