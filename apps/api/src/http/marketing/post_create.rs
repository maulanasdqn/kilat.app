use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use chrono::Utc;
use kilat_core::domain::brand_profile::format_short_text;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::media::is_public_key;
use kilat_core::domain::post::{ChangeRequest, Post, PostDraft, PostProduct, MAX_IDEA};
use kilat_core::domain::post_language::find_post_language;
use kilat_core::domain::shop::ShopReader;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::build_missing_error;
use super::credits::save_work_end;
use super::post_prices::read_product;
use super::post_products::{load_own_products, sort_products};
use super::post_setup::take_post_slot;
use super::post_source::{has_ad_words, load_request, save_product_image};
use super::posts::{build_view, PostView};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const START_EMPTY: &str = "Choose an ad, or write what you want to say.";
const AD_EMPTY: &str = "This ad has no words that we can read. Write what you want to say.";
const PRODUCT_EMPTY: &str = "Add one picture and one sentence about your product.";

#[derive(Serialize, Deserialize, utoipa::ToSchema)]
pub struct PostRequest {
    pub ad_id: Option<Uuid>,
    pub idea: Option<String>,
    pub product_id: Option<Uuid>,
    pub product_text: Option<String>,
    pub image_key: Option<String>,
}

fn build_own_product(body: &PostRequest) -> Result<PostProduct, DomainError> {
    let text = format_short_text(body.product_text.as_deref().unwrap_or_default(), MAX_IDEA);
    let key = body.image_key.clone().filter(|key| is_public_key(key));
    if text.is_empty() || key.is_none() {
        return Err(DomainError::InvalidInput(PRODUCT_EMPTY.to_string()));
    }
    Ok(PostProduct {
        title: text,
        image_key: key,
        ..PostProduct::default()
    })
}

pub async fn find_product(
    state: &AppState,
    reader: ShopReader,
    (body, idea): (&PostRequest, Option<&str>),
) -> ApiResult<PostProduct> {
    if body.product_text.is_some() {
        return Ok(build_own_product(body)?);
    }
    let mut own = load_own_products(state, reader).await?.products;
    sort_products(&mut own, (&[], idea.unwrap_or_default()));
    let found = match body.product_id {
        Some(id) => own.into_iter().find(|product| product.id == Some(id)),
        None => own.into_iter().next(),
    };
    found.ok_or_else(|| DomainError::InvalidInput(PRODUCT_EMPTY.to_string()).into())
}

async fn validate_start(
    state: &AppState,
    reader: ShopReader,
    (ad_id, idea): (Option<Uuid>, Option<&str>),
) -> ApiResult<()> {
    let Some(id) = ad_id else {
        let error = DomainError::InvalidInput(START_EMPTY.to_string());
        return idea.map(|_| ()).ok_or_else(|| error.into());
    };
    let repository = &state.marketing.repository;
    let ad = repository.find_ad(reader.catalog_id, id).await?;
    let ad = ad.ok_or_else(|| build_missing_error("ad", id))?;
    if idea.is_none() && !has_ad_words(&ad.details) {
        return Err(DomainError::InvalidInput(AD_EMPTY.to_string()).into());
    }
    Ok(())
}

pub fn start_writing(
    state: &Arc<AppState>,
    reader: ShopReader,
    (mut post, change, use_id): (Post, Option<ChangeRequest>, Option<Uuid>),
) {
    let state = state.clone();
    tokio::spawn(async move {
        let Some(service) = &state.marketing.posts.service else {
            return;
        };
        save_product_image(&state, &mut post.product).await;
        if post.words.is_empty() && post.product.link.is_some() {
            let read = read_product(&state, reader, &post.product).await;
            post.product = post.product.build_read(&read, Utc::now());
        }
        let is_done = match load_request(&state, reader, &post).await {
            Ok((mut request, ad)) => {
                request.change = change.map(|change| (change, post.words.clone()));
                service.write_post(post, (&request, ad.as_ref())).await
            }
            Err(error) => {
                service.save_failed(post, &error).await;
                false
            }
        };
        save_work_end(&state, (use_id, is_done)).await;
    });
}

#[utoipa::path(post, path = "/api/v1/posts", tag = "Posts", security(("api_key" = [])),
    request_body = PostRequest,
    responses((status = 201, body = PostView), (status = 400, description = "No product, or no words"),
              (status = 402, description = "No posts are left this month")))]
pub async fn create_post(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Json(body): Json<PostRequest>,
) -> ApiResult<(StatusCode, Json<PostView>)> {
    let reader = member.build_reader()?;
    let service = state.marketing.posts.find_service()?;
    let idea = format_short_text(body.idea.as_deref().unwrap_or_default(), MAX_IDEA);
    let idea = (!idea.is_empty()).then_some(idea);
    validate_start(&state, reader, (body.ad_id, idea.as_deref())).await?;
    let product = find_product(&state, reader, (&body, idea.as_deref())).await?;
    let use_id = take_post_slot(&state, &member).await?;
    let brands = &state.marketing.brands;
    let profile = brands.find_brand(member.workspace_id).await?;
    let language = find_post_language(&profile.countries, profile.details.language.as_deref());
    let draft = PostDraft {
        ad_id: body.ad_id,
        idea,
        product,
        language: language.to_string(),
    };
    let post = service
        .posts
        .create_post(member.workspace_id, &draft)
        .await?;
    start_writing(&state, reader, (post.clone(), None, use_id));
    Ok((StatusCode::CREATED, Json(build_view(&state, post))))
}
