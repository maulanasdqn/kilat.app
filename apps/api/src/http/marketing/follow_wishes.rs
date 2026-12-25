use std::sync::Arc;

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::Utc;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::shop::{Shop, ShopReader};
use serde::Serialize;
use uuid::Uuid;

use super::brand_follows::{count_account_follows, load_follow_limit, validate_follow_room};
use super::shop_tracking::{build_shop_request, fetch_shop, save_tracked_shop};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

#[derive(Serialize, utoipa::ToSchema)]
pub struct FollowWish {
    pub is_tracked: bool,
    pub is_reading: bool,
    pub waiting_for: String,
}

#[derive(Default, Serialize, utoipa::ToSchema)]
pub struct WishResult {
    pub followed: Vec<String>,
    pub waiting: Vec<String>,
}

async fn delete_lost_read(state: &AppState, catalog_id: Uuid, domain: &str) -> ApiResult<()> {
    let topic = build_shop_request(domain.to_string()).build_topic();
    let searches = &state.marketing.brand_state.searches;
    let found = searches.find_search(catalog_id, &topic).await?;
    if found.is_some_and(|search| search.can_start_again(Utc::now())) {
        searches.delete_search(catalog_id, &topic).await?;
    }
    Ok(())
}

pub async fn save_wish(
    state: &Arc<AppState>,
    member: &WorkspaceMember,
    domain: String,
) -> ApiResult<Response> {
    let reader = member.build_reader()?;
    let brands = &state.marketing.brands;
    let wishes = brands.list_wishes(reader.workspace_id).await?;
    let (follows, _) = count_account_follows(state, reader.workspace_id).await?;
    let (limit, _) = load_follow_limit(state, reader).await?;
    if follows + wishes.len() >= limit && !wishes.contains(&domain) {
        let message = format!("You can follow {limit} competitors. Remove one first.");
        return Err(DomainError::QuotaExceeded(message).into());
    }
    brands.save_wish(reader.workspace_id, &domain).await?;
    if member.is_confirmed {
        delete_lost_read(state, reader.catalog_id, &domain).await?;
        start_new_shop(state, reader, domain.clone());
    }
    let answer = FollowWish {
        is_tracked: false,
        is_reading: member.is_confirmed,
        waiting_for: domain,
    };
    Ok((StatusCode::ACCEPTED, Json(answer)).into_response())
}

pub(super) async fn save_followed_shop(
    state: &AppState,
    reader: ShopReader,
    (shop, domain): (&Shop, &str),
) -> ApiResult<()> {
    validate_follow_room(state, reader).await?;
    save_tracked_shop(state, reader, shop).await?;
    let brands = &state.marketing.brands;
    Ok(brands.delete_wish(reader.workspace_id, domain).await?)
}

async fn save_new_shop(state: &AppState, reader: ShopReader, domain: &str) -> ApiResult<()> {
    let shop = fetch_shop(state, reader.catalog_id, domain.to_string()).await?;
    save_followed_shop(state, reader, (&shop, domain)).await
}

pub(super) fn start_new_shop(state: &Arc<AppState>, reader: ShopReader, domain: String) {
    let state = state.clone();
    tokio::spawn(async move {
        if let Err(error) = save_new_shop(&state, reader, &domain).await {
            tracing::warn!(%domain, error = %error.0, "A shop that waited was not followed.");
        }
    });
}

async fn save_followed_shops(state: &Arc<AppState>, reader: ShopReader) -> ApiResult<WishResult> {
    let marketing = &state.marketing;
    let mut result = WishResult::default();
    for domain in marketing.brands.list_wishes(reader.workspace_id).await? {
        let shops = &marketing.shops;
        if let Some(shop) = shops.find_shop_domain(reader.catalog_id, &domain).await? {
            save_followed_shop(state, reader, (&shop, &domain)).await?;
            result.followed.push(shop.details.name);
        } else {
            start_new_shop(state, reader, domain.clone());
            result.waiting.push(domain);
        }
    }
    Ok(result)
}

pub async fn start_wishes(state: &Arc<AppState>, reader: ShopReader) -> WishResult {
    match save_followed_shops(state, reader).await {
        Ok(result) => result,
        Err(error) => {
            tracing::warn!(workspace_id = %reader.workspace_id, error = %error.0, "The shops that waited were not followed.");
            WishResult::default()
        }
    }
}
