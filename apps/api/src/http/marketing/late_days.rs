use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{NaiveDate, Utc};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_late::{list_new_moments, NewDay};
use kilat_core::domain::post_plan::{build_local_time, find_plan_moment, LocalTime, PlanTime};
use serde::{Deserialize, Serialize};

use super::post_delivery::save_new_plan;
use super::post_plans::{build_plan, load_shown_zone, PlanRequest};
use super::posts::{build_view, PostView};
use crate::add_body_rules;
use crate::http::access::WorkspaceMember;
use crate::http::body_rules::LIST_LIMIT;
use crate::http::domain_rules::post_rules::build_day_rules;
use crate::http::error::ApiResult;
use crate::http::AppState;
use zod_rs::prelude::*;

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct TimeQuery {
    pub date: NaiveDate,
    pub time: String,
    pub time_zone: Option<String>,
}

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct LateQuery {
    pub time_zone: Option<String>,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct LateRequest {
    pub posts: Vec<NewDay>,
    pub is_half_day: Option<bool>,
}

add_body_rules! {
    LateRequest => object().field("posts", array(build_day_rules()).max(LIST_LIMIT)).optional_field("is_half_day", boolean());
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct LatePost {
    pub post: PostView,
    pub time: LocalTime,
}

async fn load_planned(
    state: &AppState,
    member: &WorkspaceMember,
) -> Result<Vec<Post>, DomainError> {
    let posts = &state.marketing.posts.find_service()?.posts;
    let rows = posts.list_planned(member.workspace_id).await?;
    let now = Utc::now();
    Ok(rows.into_iter().map(|row| row.build_current(now)).collect())
}

#[utoipa::path(get, path = "/api/v1/plan/late", tag = "Posts", security(("api_key" = [])),
    params(LateQuery),
    responses((status = 200, body = Vec<LatePost>, description = "The posts that are more than 24 hours late, each with a free day. Nothing moves")))]
pub async fn list_late_days(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Query(query): Query<LateQuery>,
) -> ApiResult<Json<Vec<LatePost>>> {
    let zone = load_shown_zone(&state, &member, query.time_zone).await?;
    let rows = load_planned(&state, &member).await?;
    let clock = (zone, Utc::now());
    let found = list_new_moments(&rows, clock).into_iter();
    let found = found.map(|(post, moment)| LatePost {
        post: build_view(&state, post),
        time: build_local_time(moment, clock),
    });
    Ok(Json(found.collect()))
}

#[utoipa::path(post, path = "/api/v1/plan/late", tag = "Posts", security(("api_key" = [])),
    request_body = LateRequest,
    responses((status = 204, description = "Each late post has its new day. A post that is not late any more stays the same"),
              (status = 400, description = "One time is over. No post moved")))]
pub async fn save_late_days(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<LateRequest>,
) -> ApiResult<StatusCode> {
    let rows = load_planned(&state, &member).await?;
    let now = Utc::now();
    let mut moved = Vec::new();
    for new in body.posts {
        let found = rows.iter().find(|post| post.id == new.id);
        let Some(post) = found.filter(|post| post.is_day_over(now)) else {
            continue;
        };
        let request = PlanRequest {
            places: None,
            time: Some(PlanTime::At {
                date: new.date,
                time: new.time,
            }),
            time_zone: None,
            is_half_day: body.is_half_day,
        };
        let plan = build_plan(&state, (&member, post), &request).await?;
        moved.push(post.clone().build_planned(plan));
    }
    for post in moved {
        save_new_plan(&state, post).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(get, path = "/api/v1/plan/time", tag = "Posts", security(("api_key" = [])),
    params(TimeQuery),
    responses((status = 200, body = LocalTime, description = "The name of this day in the time zone of the brand"),
              (status = 400, description = "This time is over, or it is too far away")))]
pub async fn read_plan_time(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Query(query): Query<TimeQuery>,
) -> ApiResult<Json<LocalTime>> {
    let zone = load_shown_zone(&state, &member, query.time_zone).await?;
    let clock = (zone, Utc::now());
    let time = PlanTime::At {
        date: query.date,
        time: query.time,
    };
    let moment = find_plan_moment(&time, clock, &[])?;
    Ok(Json(build_local_time(moment, clock)))
}
