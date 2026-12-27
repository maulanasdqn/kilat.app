use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::response::IntoResponse;
use axum::Json;
use chrono::{DateTime, Utc};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::{Post, PostState};
use kilat_core::domain::post_calendar::build_calendar;
use kilat_core::domain::post_plan::{find_plan_moment, parse_zone, PlanTime, PostPlace, PostPlan};
use serde::Deserialize;
use uuid::Uuid;

use super::post_checks::find_ready_post;
use super::post_claims::validate_open_post;
use super::post_delivery::{list_auto_places, save_new_plan, validate_rest};
use super::post_review::rule::build_plan_yes;
use super::posts::{build_view, find_open_post, PostView};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const MISSING_PLACE: &str = "Choose where to post.";
const MISSING_PLAN: &str = "This post has no plan. Choose where to post first.";
const CLOSED_PLACE: &str = "kilat cannot plan a post for WordPress yet.";
const MISSING_ZONE: &str = "Send the time zone of the brand.";
const CALENDAR_TYPE: &str = "text/calendar; charset=utf-8";
const CALENDAR_FILE: &str = "attachment; filename=\"kilat-post.ics\"";

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct PlanRequest {
    pub places: Option<Vec<PostPlace>>,
    pub time: Option<PlanTime>,
    pub time_zone: Option<String>,
    pub is_half_day: Option<bool>,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct PostedRequest {
    pub place: PostPlace,
}

pub fn build_page_path(id: Uuid) -> String {
    format!("/publish/{id}")
}

pub(super) async fn load_zone(
    state: &AppState,
    member: &WorkspaceMember,
    wanted: Option<&str>,
) -> Result<chrono_tz::Tz, DomainError> {
    let brands = &state.marketing.brands;
    let saved = brands.find_brand(member.workspace_id).await?.time_zone;
    if let Some(saved) = saved {
        return parse_zone(&saved);
    }
    let zone = wanted.ok_or_else(|| DomainError::InvalidInput(MISSING_ZONE.to_string()))?;
    let zone = parse_zone(zone)?;
    let name = zone.name();
    brands.save_time_zone(member.workspace_id, name).await?;
    Ok(zone)
}

pub(super) async fn load_shown_zone(
    state: &AppState,
    member: &WorkspaceMember,
    wanted: Option<String>,
) -> Result<chrono_tz::Tz, DomainError> {
    let brands = &state.marketing.brands;
    let saved = brands.find_brand(member.workspace_id).await?.time_zone;
    let name = saved.or(wanted);
    name.map_or(Ok(chrono_tz::Tz::UTC), |name| parse_zone(&name))
}

pub async fn format_brand_day(
    state: &AppState,
    (id, moment): (Uuid, DateTime<Utc>),
) -> Result<String, DomainError> {
    let saved = state.marketing.brands.find_brand(id).await?.time_zone;
    let zone = saved.map_or(Ok(chrono_tz::Tz::UTC), |name| parse_zone(&name))?;
    Ok(moment.with_timezone(&zone).format("%B %-d").to_string())
}

fn list_places(body: &PlanRequest, post: &Post) -> Result<Vec<PostPlace>, DomainError> {
    let old = post.plan.as_ref().map(|plan| plan.places.clone());
    let mut places = body.places.clone().or(old).unwrap_or_default();
    places.sort_unstable();
    places.dedup();
    if places.is_empty() {
        return Err(DomainError::InvalidInput(MISSING_PLACE.to_string()));
    }
    Ok(places)
}

pub(super) async fn build_plan(
    state: &AppState,
    (member, post): (&WorkspaceMember, &Post),
    body: &PlanRequest,
) -> Result<PostPlan, DomainError> {
    validate_rest(post)?;
    let places = list_places(body, post)?;
    post.validate_places(&places)?;
    let is_closed = state.marketing.blog.service.is_none();
    if is_closed && places.contains(&PostPlace::Wordpress) {
        return Err(DomainError::InvalidInput(CLOSED_PLACE.to_string()));
    }
    let owned = (member.workspace_id, post);
    let auto_places = list_auto_places(state, owned, &places).await?;
    let zone = load_zone(state, member, body.time_zone.as_deref()).await?;
    let was_half_day = post.plan.as_ref().is_some_and(|plan| plan.is_half_day);
    let old = post.plan.as_ref().map(|plan| plan.goes_out_at);
    let goes_out_at = match (&body.time, old) {
        (None, Some(old)) => old,
        (time, _) => {
            let posts = &state.marketing.posts.find_service()?.posts;
            let rows = posts.list_planned(member.workspace_id).await?;
            let others = rows.iter().filter(|row| row.id != post.id);
            let planned = others.filter_map(|row| Some(row.plan.as_ref()?.goes_out_at));
            let planned: Vec<_> = planned.collect();
            let time = time.as_ref().unwrap_or(&PlanTime::Next);
            find_plan_moment(time, (zone, Utc::now()), &planned)?
        }
    };
    Ok(PostPlan {
        places,
        auto_places,
        goes_out_at,
        time_zone: zone.name().to_string(),
        planned_by: member.person_id,
        can_remind: member.can_remind,
        is_half_day: body.is_half_day.unwrap_or(was_half_day),
        yes: build_plan_yes(state, member, post).await?,
    })
}

async fn save_plan_change(state: &AppState, post: Post) -> ApiResult<Json<PostView>> {
    let post = save_new_plan(state, post).await?;
    Ok(Json(build_view(state, post)))
}

#[utoipa::path(post, path = "/api/v1/posts/{id}/plan", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")), request_body = PlanRequest,
    responses((status = 200, body = PostView, description = "The post has a plan. With no time, kilat uses the next free day"),
              (status = 400, description = "No place, an old time, or a sentence needs a check")))]
pub async fn save_plan(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(body): ValidJson<PlanRequest>,
) -> ApiResult<Json<PostView>> {
    let post = find_ready_post(&state, &member, id).await?;
    if post.plan.is_none() {
        validate_open_post(&post)?;
    }
    let plan = build_plan(&state, (&member, &post), &body).await?;
    save_plan_change(&state, post.build_planned(plan)).await
}

#[utoipa::path(delete, path = "/api/v1/posts/{id}/plan", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = PostView, description = "The post stays, with no plan")))]
pub async fn delete_plan(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<PostView>> {
    let post = find_ready_post(&state, &member, id).await?;
    validate_rest(&post)?;
    save_plan_change(&state, Post { plan: None, ..post }.build_new_stock()).await
}

#[utoipa::path(post, path = "/api/v1/posts/{id}/posted", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")), request_body = PostedRequest,
    responses((status = 200, body = PostView, description = "The person posted it in this place")))]
pub async fn save_posted(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(body): ValidJson<PostedRequest>,
) -> ApiResult<Json<PostView>> {
    let post = find_open_post(&state, &member, id).await?;
    let mut places = post.plan.iter().flat_map(|plan| &plan.places);
    if post.state == PostState::Writing || !places.any(|place| *place == body.place) {
        return Ok(Json(build_view(&state, post)));
    }
    validate_rest(&post)?;
    post.validate_yes()?;
    save_plan_change(&state, post.build_posted(body.place, Utc::now())).await
}

#[utoipa::path(get, path = "/api/v1/posts/{id}/calendar", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, content_type = "text/calendar", description = "A calendar file with an alarm"),
              (status = 404, description = "The post has no plan")))]
pub async fn read_calendar(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<impl IntoResponse> {
    let post = find_open_post(&state, &member, id).await?;
    let plan = post.plan.as_ref();
    let plan = plan.ok_or_else(|| DomainError::NotFound(MISSING_PLAN.to_string()))?;
    let service = &state.accounts.service;
    let link = service.build_page_link(&build_page_path(id));
    let file = build_calendar(&post, (plan, &link), Utc::now());
    let headers = [
        (CONTENT_TYPE, CALENDAR_TYPE),
        (CONTENT_DISPOSITION, CALENDAR_FILE),
    ];
    Ok((headers, file))
}
