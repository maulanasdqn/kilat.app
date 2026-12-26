pub mod answers;
pub mod free;
pub mod late_note;
pub mod links;
pub mod readers;
pub mod rule;
pub mod yes;
pub mod yes_mails;

use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::Json;
use chrono::Utc;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::{Post, PostWords};
use kilat_core::domain::post_plan::{
    build_local_time, find_plan_moment, LocalTime, PlanTime, PostPlace,
};
use kilat_core::domain::post_review::list_open_posts;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::post_checks::find_ready_post;
use super::post_claims::{validate_fresh_price, validate_open_post};
use super::post_delivery::save_new_plan;
use super::post_plans::{build_plan, load_shown_zone, PlanRequest};
use super::post_week::list_last_places;
use super::posts::{build_view, PostView};
use crate::add_body_rules;
use crate::http::access::WorkspaceMember;
use crate::http::body_rules::build_link_rule;
use crate::http::domain_rules::post_rules::build_word_rules;
use crate::http::error::ApiResult;
use crate::http::post_body_rules::add_plan_fields;
use crate::http::AppState;
use zod_rs::prelude::*;

const CHANGED_POST: &str = "This post changed after you opened it. Read the new words first.";

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct ReviewQuery {
    pub time_zone: Option<String>,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct ReviewRequest {
    #[serde(flatten)]
    pub plan: PlanRequest,
    pub words: PostWords,
    pub image_key: Option<String>,
}

add_body_rules! {
    ReviewRequest => add_plan_fields(object()).field("words", build_word_rules()).optional_field("image_key", build_link_rule());
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct PostReview {
    pub posts: Vec<PostView>,
    pub places: Vec<PostPlace>,
    pub time: LocalTime,
}

async fn load_review(
    state: &AppState,
    member: &WorkspaceMember,
    time_zone: Option<String>,
) -> Result<PostReview, DomainError> {
    let zone = load_shown_zone(state, member, time_zone).await?;
    let posts = &state.marketing.posts.find_service()?.posts;
    let (rows, planned) = tokio::try_join!(
        posts.list_posts(member.workspace_id),
        posts.list_planned(member.workspace_id),
    )?;
    let now = Utc::now();
    let plans = planned.iter().filter_map(|post| post.plan.as_ref());
    let moments: Vec<_> = plans.map(|plan| plan.goes_out_at).collect();
    let next = find_plan_moment(&PlanTime::Next, (zone, now), &moments)?;
    let weekly = posts.find_weekly(member.workspace_id).await?;
    let weekly = weekly.filter(|weekly| weekly.is_on);
    let mut places = weekly.map_or_else(|| list_last_places(&planned), |weekly| weekly.places);
    if places.is_empty() {
        places.push(PostPlace::Instagram);
    }
    let rows = rows.into_iter().map(|post| post.build_current(now));
    let open = list_open_posts(rows.collect(), now).into_iter();
    Ok(PostReview {
        posts: open.map(|post| build_view(state, post)).collect(),
        places,
        time: build_local_time(next, (zone, now)),
    })
}

#[utoipa::path(get, path = "/api/v1/posts/review", tag = "Posts", security(("api_key" = [])),
    params(ReviewQuery),
    responses((status = 200, body = PostReview, description = "The finished posts with no plan, and the next free time")))]
pub async fn read_review(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Query(query): Query<ReviewQuery>,
) -> ApiResult<Json<PostReview>> {
    Ok(Json(load_review(&state, &member, query.time_zone).await?))
}

#[utoipa::path(post, path = "/api/v1/posts/{id}/review", tag = "Posts",
    security(("api_key" = [])), request_body = ReviewRequest,
    params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = PostReview, description = "The post has a plan. The answer has the posts with no plan"),
              (status = 400, description = "A sentence needs a check, or the price is old"),
              (status = 409, description = "The words or the picture changed")))]
pub async fn save_reviewed_plan(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(body): ValidJson<ReviewRequest>,
) -> ApiResult<Json<PostReview>> {
    let post = find_ready_post(&state, &member, id).await?;
    if !post.is_same_post(&body.words, body.image_key.as_deref()) {
        return Err(DomainError::AlreadyExists(CHANGED_POST.to_string()).into());
    }
    validate_open_post(&post)?;
    validate_fresh_price(&post)?;
    let plan = build_plan(&state, (&member, &post), &body.plan).await?;
    let planned_post = Post {
        plan: Some(plan),
        problem: None,
        ..post
    };
    save_new_plan(&state, planned_post).await?;
    let time_zone = body.plan.time_zone;
    Ok(Json(load_review(&state, &member, time_zone).await?))
}
