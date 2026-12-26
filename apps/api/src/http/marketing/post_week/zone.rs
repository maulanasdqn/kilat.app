use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use kilat_core::domain::post_plan::parse_zone;
use serde::Deserialize;
use zod_rs::prelude::*;

use super::super::post_plans::load_zone;
use crate::add_request_schema;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::valid_json::ValidJson;
use crate::http::AppState;

#[derive(Debug, Deserialize, utoipa::ToSchema, ZodSchema)]
pub struct ZoneRequest {
    #[zod(max_length(500))]
    pub time_zone: String,
}

add_request_schema!(ZoneRequest);

#[utoipa::path(put, path = "/api/v1/plan/zone", tag = "Posts", security(("api_key" = [])),
    request_body = ZoneRequest,
    responses((status = 204, description = "Each planned post keeps its time on the clock"),
              (status = 400, description = "kilat does not know this time zone")))]
pub async fn save_zone(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<ZoneRequest>,
) -> ApiResult<StatusCode> {
    let zone = parse_zone(&body.time_zone)?;
    let workspace_id = member.workspace_id;
    let brands = &state.marketing.brands;
    brands.save_time_zone(workspace_id, zone.name()).await?;
    let posts = &state.marketing.posts.find_service()?.posts;
    for post in posts.list_planned(workspace_id).await? {
        if let Some(plan) = post.plan.clone() {
            let moved = post.build_planned(plan.build_moved(zone));
            posts.save_post(&moved).await?;
        }
    }
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path = "/api/v1/plan/zone", tag = "Posts", security(("api_key" = [])),
    request_body = ZoneRequest,
    responses((status = 204, description = "The brand has a time zone. A saved time zone stays the same"),
              (status = 400, description = "kilat does not know this time zone")))]
pub async fn save_first_zone(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<ZoneRequest>,
) -> ApiResult<StatusCode> {
    load_zone(&state, &member, Some(&body.time_zone)).await?;
    Ok(StatusCode::NO_CONTENT)
}
