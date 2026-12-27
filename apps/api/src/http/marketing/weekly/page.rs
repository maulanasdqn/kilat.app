use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, NaiveTime, Utc};
use chrono_tz::Tz;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post_plan::{build_local_time, find_moment, LocalTime, PostPlace};
use kilat_core::domain::weekly_posts::{
    count_clean_posts, find_next_monday, WeeklyEnd, WeeklyPosts, CLEAN_WANTED, FIRST_HOUR,
    FIRST_WEEKLY, MOST_WEEKLY,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::ideas::{load_idea_next, load_sources, IdeaNext};
use super::turns::find_member;
use crate::add_body_rules;
use crate::http::access::WorkspaceMember;
use crate::http::body_rules::build_count_rule;
use crate::http::body_rules::build_name_list;
use crate::http::body_rules::build_name_rule;
use crate::http::error::ApiResult;
use crate::http::marketing::idea_wait::load_idea_wait;
use crate::http::marketing::post_plans::{load_shown_zone, load_zone};
use crate::http::marketing::post_setup::load_allowance;
use crate::http::marketing::results::ZoneQuery;
use crate::http::marketing::write_stop::WriteStop;
use crate::http::AppState;
use zod_rs::prelude::*;

const WRONG_COUNT: &str = "Choose one to four posts for each week.";
const MISSING_PLACE: &str = "Choose where to post.";
const CLOSED_PLACE: &str = "kilat cannot plan a post for WordPress yet.";
const PERSON_ONLY: &str = "Log in to kilat to start this.";

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct WeeklyRequest {
    pub count: usize,
    pub places: Vec<PostPlace>,
    pub time_zone: Option<String>,
}

add_body_rules! {
    WeeklyRequest => object().field("count", build_count_rule()).field("places", build_name_list()).optional_field("time_zone", build_name_rule());
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct CreditNext {
    pub can_add: bool,
    pub has_open_bill: bool,
    pub opens_at: Option<DateTime<Utc>>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct WeeklyView {
    pub is_on: bool,
    pub count: usize,
    pub most: usize,
    pub places: Vec<PostPlace>,
    pub next: LocalTime,
    pub post_credits: Option<i64>,
    pub posts_left: i64,
    #[serde(flatten)]
    pub next_credits: CreditNext,
    #[serde(flatten)]
    pub idea_next: IdeaNext,
    pub stop: Option<WriteStop>,
    pub can_remind: bool,
    pub clean_posts: usize,
    pub clean_wanted: usize,
    pub last: Option<WeeklyEnd>,
}

fn build_next_time(weekly: Option<&WeeklyPosts>, (zone, now): (Tz, DateTime<Utc>)) -> LocalTime {
    let today = now.with_timezone(&zone).date_naive();
    let saved = weekly.map(|weekly| weekly.next_monday);
    let monday = saved.filter(|monday| *monday >= today);
    let monday = monday.unwrap_or_else(|| find_next_monday(zone, now));
    let time = NaiveTime::from_hms_opt(FIRST_HOUR, 0, 0).unwrap_or_default();
    build_local_time(find_moment(zone, (monday, time)), (zone, now))
}

async fn load_weekly_view(
    state: &AppState,
    member: &WorkspaceMember,
    zone: Tz,
) -> Result<WeeklyView, DomainError> {
    let posts = &state.marketing.posts.find_service()?.posts;
    let weekly = posts.find_weekly(member.workspace_id).await?;
    let loaded = load_sources(state, member).await;
    let (sources, _) = loaded.map_err(|error| error.0)?;
    let allowance = load_allowance(state, member).await?;
    let wait = load_idea_wait(state, member, &allowance).await?;
    let is_on = match weekly.as_ref().filter(|weekly| weekly.is_on) {
        Some(weekly) => find_member(state, weekly).await?.is_some(),
        None => false,
    };
    let shown = weekly.as_ref().filter(|_| is_on);
    let credits = allowance.credits.as_ref();
    Ok(WeeklyView {
        is_on,
        count: weekly.as_ref().map_or(FIRST_WEEKLY, |row| row.count),
        most: MOST_WEEKLY,
        next: build_next_time(shown, (zone, Utc::now())),
        post_credits: credits.map(|line| line.post),
        posts_left: allowance.count_open_posts(),
        next_credits: CreditNext {
            can_add: wait.can_add(),
            has_open_bill: wait.has_open_bill,
            opens_at: wait.opens_at,
        },
        idea_next: load_idea_next(state, (member, &sources)).await?,
        stop: credits.and_then(|line| line.stop),
        can_remind: member.can_remind,
        clean_posts: count_clean_posts(&sources.posts).min(CLEAN_WANTED),
        clean_wanted: CLEAN_WANTED,
        last: shown.and_then(|weekly| weekly.last),
        places: weekly.map(|weekly| weekly.places).unwrap_or_default(),
    })
}

fn validate_request(state: &AppState, body: &WeeklyRequest) -> Result<(), DomainError> {
    let build_error = |text: &str| Err(DomainError::InvalidInput(text.to_string()));
    let is_closed = state.marketing.blog.service.is_none();
    if !(1..=MOST_WEEKLY).contains(&body.count) {
        return build_error(WRONG_COUNT);
    }
    if body.places.is_empty() {
        return build_error(MISSING_PLACE);
    }
    if is_closed && body.places.contains(&PostPlace::Wordpress) {
        return build_error(CLOSED_PLACE);
    }
    Ok(())
}

fn find_person(member: &WorkspaceMember) -> Result<Uuid, DomainError> {
    let person_id = member.person_id;
    person_id.ok_or_else(|| DomainError::Forbidden(PERSON_ONLY.to_string()))
}

#[utoipa::path(get, path = "/api/v1/plan/weekly", tag = "Posts", security(("api_key" = [])),
    params(ZoneQuery),
    responses((status = 200, body = WeeklyView,
        description = "The posts that kilat makes each Monday, and what they cost")))]
pub async fn read_weekly(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Query(query): Query<ZoneQuery>,
) -> ApiResult<Json<WeeklyView>> {
    let zone = load_shown_zone(&state, &member, query.time_zone).await?;
    Ok(Json(load_weekly_view(&state, &member, zone).await?))
}

#[utoipa::path(put, path = "/api/v1/plan/weekly", tag = "Posts", security(("api_key" = [])),
    request_body = WeeklyRequest,
    responses((status = 200, body = WeeklyView,
        description = "kilat makes posts each Monday. No post goes out before a person says yes"),
              (status = 400, description = "No place, or a wrong number of posts"),
              (status = 403, description = "The person did not confirm the email")))]
pub async fn save_weekly(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<WeeklyRequest>,
) -> ApiResult<Json<WeeklyView>> {
    let person_id = find_person(&member)?;
    member.validate_confirmed()?;
    validate_request(&state, &body)?;
    let posts = &state.marketing.posts.find_service()?.posts;
    let zone = load_zone(&state, &member, body.time_zone.as_deref()).await?;
    let old = posts.find_weekly(member.workspace_id).await?;
    let old = old.filter(|weekly| weekly.is_on);
    let mut places = body.places;
    places.sort_unstable();
    places.dedup();
    let weekly = WeeklyPosts {
        workspace_id: member.workspace_id,
        person_id,
        is_on: true,
        count: body.count,
        places,
        next_monday: old.as_ref().map_or_else(
            || find_next_monday(zone, Utc::now()),
            |weekly| weekly.next_monday,
        ),
        last: old.and_then(|weekly| weekly.last),
    };
    posts.save_weekly(&weekly).await?;
    Ok(Json(load_weekly_view(&state, &member, zone).await?))
}

#[utoipa::path(delete, path = "/api/v1/plan/weekly", tag = "Posts", security(("api_key" = [])),
    responses((status = 204, description = "kilat makes no more posts on Monday. The old posts stay")))]
pub async fn stop_weekly(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<StatusCode> {
    let posts = &state.marketing.posts.find_service()?.posts;
    posts.stop_weekly(member.workspace_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
