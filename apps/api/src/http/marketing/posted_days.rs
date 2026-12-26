use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use chrono::{DateTime, Utc};
use kilat_core::domain::post::Post;
use kilat_core::domain::post_plan::{LocalTime, PostPlace, PostedPlace};
use kilat_core::domain::post_round::PostedDay;
use kilat_core::domain::post_yes::PlanYes;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::post_delivery::{save_new_plan, validate_rest};
use super::post_review::rule::has_yes_duty;
use super::posts::{build_view, find_open_post, PostView};
use crate::add_body_rules;
use crate::http::access::WorkspaceMember;
use crate::http::body_rules::build_name_rule;
use crate::http::error::ApiResult;
use crate::http::AppState;
use zod_rs::prelude::*;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct PostedCorrection {
    pub place: PostPlace,
    pub posted_at: DateTime<Utc>,
    pub day: PostedDay,
}

add_body_rules! {
    PostedCorrection => object().field("place", build_name_rule()).field("posted_at", build_name_rule()).field("day", object());
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct PostedTurn {
    pub place: PostPlace,
    pub posted_at: DateTime<Utc>,
    pub local: LocalTime,
    pub is_auto: bool,
    pub link: Option<String>,
    pub turn: String,
}

fn build_turn(posted: &PostedPlace, now: DateTime<Utc>) -> PostedTurn {
    PostedTurn {
        place: posted.place,
        posted_at: posted.posted_at,
        local: posted.build_local(now),
        is_auto: posted.is_auto,
        link: posted.link.clone(),
        turn: posted.build_turn(),
    }
}

pub fn list_turns(post: &Post, now: DateTime<Utc>) -> Vec<PostedTurn> {
    let rows = post.list_round().into_iter();
    rows.map(|row| build_turn(row, now)).collect()
}

#[utoipa::path(put, path = "/api/v1/posts/{id}/posted", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")), request_body = PostedCorrection,
    responses((status = 200, body = PostView, description = "The day is correct, or the place is in the plan again"),
              (status = 400, description = "The day is not possible, or kilat posted it")))]
pub async fn save_posted_day(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(body): ValidJson<PostedCorrection>,
) -> ApiResult<Json<PostView>> {
    let post = find_open_post(&state, &member, id).await?;
    validate_rest(&post)?;
    let had_plan = post.plan.is_some();
    let is_asked = has_yes_duty(&state, &member).await?;
    let turn = (body.place, body.posted_at);
    let mut post = post.build_corrected((turn, body.day), (member.person_id, Utc::now()))?;
    if let Some(plan) = post.plan.as_mut().filter(|_| !had_plan) {
        plan.can_remind = member.can_remind;
        plan.yes = is_asked.then(PlanYes::default);
    }
    let post = save_new_plan(&state, post).await?;
    Ok(Json(build_view(&state, post)))
}
