use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use chrono::{DateTime, Duration, Utc};
use futures_util::stream::{self, StreamExt};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post_plan::{OwnedPost, PlanTurn};
use kilat_core::domain::post_stock::StockChoice;
use kilat_core::domain::shop::ShopReader;
use serde::Deserialize;
use uuid::Uuid;
use zod_rs::prelude::*;

use super::super::due_letters::send_back_mail;
use super::super::post_checks::find_ready_post;
use super::super::post_delivery::{save_new_plan, validate_rest};
use super::super::posts::{build_view, PostView};
use super::update_price;
use crate::add_body_rules;
use crate::http::access::WorkspaceMember;
use crate::http::body_rules::build_name_rule;
use crate::http::error::ApiResult;
use crate::http::valid_json::ValidJson;
use crate::http::AppState;

const SHOP_READS: usize = 4;
const PRICE_MINUTES: i64 = 6 * 60;
const STOCK_MINUTES: i64 = 30;
const LATEST_HOURS: i64 = 24;
const LOOK_HOURS: i64 = 24;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct StockRequest {
    pub choice: StockChoice,
}

add_body_rules! {
    StockRequest => object().field("choice", build_name_rule());
}

async fn read_shop(state: &AppState, owned: OwnedPost) -> Result<(), DomainError> {
    let Some(catalog_id) = state.accounts.catalog_id else {
        return Ok(());
    };
    let reader = ShopReader {
        catalog_id,
        workspace_id: owned.workspace_id,
    };
    let was_back = owned.post.is_stock_back();
    let post = update_price(state, reader, (owned.post, false)).await?;
    if post.is_stock_back() && !was_back {
        let owned = OwnedPost { post, ..owned };
        send_back_mail(state, (&owned, Utc::now())).await?;
    }
    Ok(())
}

async fn read_shops(state: &AppState, rows: Vec<OwnedPost>) {
    let reads = rows.into_iter().map(|owned| async move {
        let id = owned.post.id;
        if let Err(error) = read_shop(state, owned).await {
            tracing::error!(%id, %error, "The shop of a planned post was not read.");
        }
    });
    let reads = stream::iter(reads).buffer_unordered(SHOP_READS);
    reads.collect::<Vec<()>>().await;
}

pub async fn read_planned(state: &AppState, now: DateTime<Utc>) -> Result<(), DomainError> {
    let posts = &state.marketing.posts.find_service()?.posts;
    let since = now - Duration::hours(LATEST_HOURS);
    for (turn, minutes) in [
        (PlanTurn::ReadPrice, PRICE_MINUTES),
        (PlanTurn::ReadStock, STOCK_MINUTES),
    ] {
        let until = now + Duration::minutes(minutes);
        let mut rows = posts.take_due(turn, (since, until)).await?;
        rows.retain(|row| row.post.is_price_old(now) || row.post.is_stock_old(now));
        read_shops(state, rows).await;
    }
    Ok(())
}

pub async fn read_waiting(state: &AppState, now: DateTime<Utc>) -> Result<(), DomainError> {
    let posts = &state.marketing.posts.find_service()?.posts;
    let before = now - Duration::hours(LOOK_HOURS);
    let rows = posts.take_stock_looks((before, now)).await?;
    read_shops(state, rows).await;
    Ok(())
}

#[utoipa::path(post, path = "/api/v1/posts/{id}/stock", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")), request_body = StockRequest,
    responses((status = 200, body = PostView, description = "The post waits for the product, or it goes out with no other question"),
              (status = 409, description = "This post does not wait for a product")))]
pub async fn save_stock_choice(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(body): ValidJson<StockRequest>,
) -> ApiResult<Json<PostView>> {
    let post = find_ready_post(&state, &member, id).await?;
    validate_rest(&post)?;
    let choice = (body.choice, member.person_id);
    let post = post.build_stock_choice(choice, Utc::now())?;
    let post = save_new_plan(&state, post).await?;
    Ok(Json(build_view(&state, post)))
}
