pub mod zone;

use std::sync::Arc;

use axum::extract::{Query, State};
use axum::Json;
use chrono::{DateTime, Days, NaiveDate, Utc};
use chrono_tz::Tz;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::{Post, PostState};
use kilat_core::domain::post_plan::{build_local_time, PostPlace, PostedPlace};
use kilat_core::domain::post_review::list_open_posts;
use kilat_core::domain::yes_rule::YesRule;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::post_plans::load_shown_zone;
use super::post_review::rule::load_yes_rule;
use super::posts::{build_view, PostView};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const WEEK_DAYS: u64 = 7;
const MAX_WEEKS: i32 = 52;

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct WeekQuery {
    #[serde(default)]
    pub week: i32,
    pub time_zone: Option<String>,
}

async fn count_asked(
    state: &AppState,
    (workspace_id, rows): (Uuid, &[Post]),
    now: DateTime<Utc>,
) -> Result<usize, DomainError> {
    let count = rows.iter().filter(|post| post.is_asked(now)).count();
    if count > 0 && load_yes_rule(state, workspace_id).await? == YesRule::Guest {
        return Ok(0);
    }
    Ok(count)
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct PostedRow {
    pub place: PostPlace,
    pub day: String,
    pub time: Option<String>,
    pub is_auto: bool,
    pub link: Option<String>,
    pub posted_at: DateTime<Utc>,
    pub post: PostView,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct PlanDay {
    pub date: NaiveDate,
    pub weekday: String,
    pub planned: Vec<PostView>,
    pub posted: Vec<PostedRow>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct PostWeek {
    pub today: NaiveDate,
    pub time_zone: String,
    pub zone_name: String,
    pub due: Vec<PostView>,
    pub missed: Vec<PostView>,
    pub ready: Vec<PostView>,
    pub days: Vec<PlanDay>,
    pub last_places: Vec<PostPlace>,
    pub asked: usize,
    pub is_first: bool,
    pub can_remind: bool,
}

fn find_week_start(today: NaiveDate, week: i32) -> NaiveDate {
    let week = week.clamp(-MAX_WEEKS, MAX_WEEKS);
    let days = Days::new(u64::from(week.unsigned_abs()) * WEEK_DAYS);
    let moved = if week < 0 {
        today.checked_sub_days(days)
    } else {
        today.checked_add_days(days)
    };
    moved.unwrap_or(today)
}

pub(super) fn list_last_places(rows: &[Post]) -> Vec<PostPlace> {
    let used = rows.iter().filter_map(Post::find_last_places);
    let last = used.max_by_key(|(moment, _)| *moment);
    last.map(|(_, places)| places).unwrap_or_default()
}

fn build_day(
    state: &AppState,
    (rows, zone, now): (&[Post], Tz, DateTime<Utc>),
    date: NaiveDate,
) -> PlanDay {
    let is_day = |moment| build_local_time(moment, (zone, now)).date == date;
    let planned = rows.iter().filter(|post| {
        let plan = post.plan.as_ref();
        plan.is_some_and(|plan| plan.goes_out_at > now && is_day(plan.goes_out_at))
    });
    let mut planned: Vec<&Post> = planned.collect();
    planned.sort_by_key(|post| post.plan.as_ref().map(|plan| plan.goes_out_at));
    let mut posted = Vec::new();
    for post in rows {
        let found = post.posted.iter().filter(|posted| is_day(posted.posted_at));
        posted.extend(found.map(|found| (found, post)));
    }
    posted.sort_by_key(|(found, _)| found.posted_at);
    let build_row = |(found, post): (&PostedPlace, &Post)| {
        let local = build_local_time(found.posted_at, (zone, now));
        PostedRow {
            day: local.day,
            place: found.place,
            time: found.marked_at.is_none().then_some(local.time),
            posted_at: found.posted_at,
            is_auto: found.is_auto,
            link: found.link.clone(),
            post: build_view(state, post.clone()),
        }
    };
    PlanDay {
        date,
        weekday: date.format("%A").to_string(),
        planned: planned
            .into_iter()
            .map(|post| build_view(state, post.clone()))
            .collect(),
        posted: posted.into_iter().map(build_row).collect(),
    }
}

async fn load_rows(state: &AppState, member: &WorkspaceMember) -> Result<Vec<Post>, DomainError> {
    let posts = &state.marketing.posts.find_service()?.posts;
    let rows = posts.list_planned(member.workspace_id).await?;
    let now = Utc::now();
    Ok(rows.into_iter().map(|row| row.build_current(now)).collect())
}

fn list_past(state: &AppState, rows: &[Post], is_shown: impl Fn(&Post) -> bool) -> Vec<PostView> {
    let mut due: Vec<&Post> = rows.iter().filter(|post| is_shown(post)).collect();
    due.sort_by_key(|post| post.plan.as_ref().map(|plan| plan.goes_out_at));
    let views = due.into_iter().map(|post| build_view(state, post.clone()));
    views.collect()
}

#[utoipa::path(get, path = "/api/v1/plan", tag = "Posts", security(("api_key" = [])),
    params(WeekQuery),
    responses((status = 200, body = PostWeek, description = "Seven days from today, and the posts that are due now")))]
pub async fn read_week(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Query(query): Query<WeekQuery>,
) -> ApiResult<Json<PostWeek>> {
    let zone = load_shown_zone(&state, &member, query.time_zone).await?;
    let rows = load_rows(&state, &member).await?;
    let drafts = &state.marketing.posts.find_service()?.posts;
    let drafts = drafts.list_posts(member.workspace_id).await?;
    let now = Utc::now();
    let today = build_local_time(now, (zone, now));
    let start = find_week_start(today.date, query.week);
    let days = start
        .iter_days()
        .take(usize::try_from(WEEK_DAYS).unwrap_or(7));
    Ok(Json(PostWeek {
        today: today.date,
        time_zone: zone.name().to_string(),
        zone_name: today.zone_name,
        due: list_past(&state, &rows, |post| post.is_due(now)),
        missed: list_past(&state, &rows, |post| post.is_missed(now)),
        ready: list_open_posts(drafts, now)
            .into_iter()
            .filter(|post| post.state == PostState::Ready)
            .map(|post| build_view(&state, post))
            .collect(),
        days: days
            .map(|date| build_day(&state, (&rows, zone, now), date))
            .collect(),
        last_places: list_last_places(&rows),
        asked: count_asked(&state, (member.workspace_id, &rows), now).await?,
        is_first: rows.len() < 2,
        can_remind: state.accounts.has_mail && member.can_remind,
    }))
}
