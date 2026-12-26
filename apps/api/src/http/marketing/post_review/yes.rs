use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use kilat_core::domain::account::MemberRole;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_yes::YesStep;
use kilat_core::domain::team::TeamPerson;
use kilat_core::domain::yes_rule::YesRule;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use zod_rs::prelude::*;

use super::super::post_claims::{validate_fresh_price, validate_open_post};
use super::super::post_delivery::{save_new_plan, validate_rest};
use super::super::posts::{build_view, find_open_post, PostView};
use super::answers::{find_asked_post, save_answer};
use super::readers::list_asked_posts;
use super::rule::load_yes_rule;
use crate::add_body_rules;
use crate::http::access::WorkspaceMember;
use crate::http::body_rules::{build_long_rule, build_uuid_rule};
use crate::http::error::ApiResult;
use crate::http::valid_json::ValidJson;
use crate::http::AppState;

const OWNER_ONLY: &str = "Only the owner says yes to a post.";
const OWN_YES: &str = "You said yes to this post. Take back your yes first.";
const OTHER_YES: &str = "A different person said yes to this post.";

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct YesRequest {
    pub key: Uuid,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct WishRequest {
    pub key: Uuid,
    pub text: String,
}

add_body_rules! {
    YesRequest => object().field("key", build_uuid_rule());
    WishRequest => object().field("key", build_uuid_rule()).field("text", build_long_rule());
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct AskedPost {
    pub post: PostView,
    pub planner: Option<String>,
    pub maker: Option<String>,
    pub is_yours: bool,
    pub is_own: bool,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct AskedList {
    pub posts: Vec<AskedPost>,
    pub owner: Option<String>,
    pub guests: Vec<String>,
    pub rule: YesRule,
}

pub fn validate_owner(member: &WorkspaceMember) -> Result<(), DomainError> {
    match member.role {
        MemberRole::Owner => Ok(()),
        MemberRole::Editor => Err(DomainError::Forbidden(OWNER_ONLY.to_string())),
    }
}

fn find_planner<'a>(people: &'a [TeamPerson], post: &Post) -> Option<&'a TeamPerson> {
    let planner = post.plan.as_ref()?.planned_by?;
    people.iter().find(|person| person.id == planner)
}

pub fn find_maker(people: &[TeamPerson], post: &Post) -> Option<TeamPerson> {
    let maker = post.find_maker_id()?;
    let found = people.iter().find(|person| person.id == maker);
    found.or_else(|| find_planner(people, post)).cloned()
}

pub fn find_owner(people: &[TeamPerson]) -> Option<&TeamPerson> {
    let mut people = people.iter();
    people.find(|person| person.role == MemberRole::Owner)
}

pub fn hide_wish(mut post: Post) -> Post {
    let yes = post.plan.as_mut().and_then(|plan| plan.yes.as_mut());
    if let Some(yes) = yes {
        yes.wish = None;
    }
    post
}

pub fn build_asked(
    state: &AppState,
    (member, people): (&WorkspaceMember, &[TeamPerson]),
    post: Post,
) -> AskedPost {
    let is_guest = member.guest_email.is_some();
    let planner = find_planner(people, &post);
    let maker = find_maker(people, &post);
    let is_reader = |person: &TeamPerson| {
        !is_guest && person.role == MemberRole::Owner && member.role == MemberRole::Owner
    };
    let mut asked = AskedPost {
        planner: planner.map(|person| person.email.clone()),
        is_yours: planner.is_some_and(is_reader),
        is_own: maker.as_ref().is_some_and(is_reader),
        maker: maker.map(|person| person.email),
        post: build_view(state, post),
    };
    if is_guest {
        asked.post.post = hide_wish(asked.post.post);
    }
    asked
}

#[utoipa::path(get, path = "/api/v1/posts/yes", tag = "Posts", security(("api_key" = [])),
    responses((status = 200, body = AskedList, description = "The posts that wait for the yes of the owner. The nearest day is first")))]
pub async fn list_asked(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<AskedList>> {
    let rows = list_asked_posts(&state, member.workspace_id).await?;
    let guests = state.accounts.guests.list_guests(member.workspace_id);
    let guests = guests.await?.into_iter().filter(|guest| !guest.is_stopped);
    let people = state.accounts.service.list_team(member.workspace_id);
    let people = people.await?;
    let build_row = |post| build_asked(&state, (&member, &people), post);
    let rows = rows.into_iter().map(build_row);
    Ok(Json(AskedList {
        posts: rows.collect(),
        owner: find_owner(&people).map(|person| person.email.clone()),
        guests: guests.map(|guest| guest.email).collect(),
        rule: load_yes_rule(&state, member.workspace_id).await?,
    }))
}

#[utoipa::path(put, path = "/api/v1/posts/{id}/yes", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")), request_body = YesRequest,
    responses((status = 200, body = PostView, description = "The owner said yes. The post goes out on its day"),
              (status = 403, description = "Only the owner says yes"),
              (status = 409, description = "The post changed, its day is over, or a different person was first")))]
pub async fn save_yes(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(body): ValidJson<YesRequest>,
) -> ApiResult<Json<PostView>> {
    let post = find_asked_post(&state, &member, (id, body.key)).await?;
    let old = post.find_yes_step();
    if old == YesStep::Given {
        return Ok(Json(build_view(&state, post)));
    }
    validate_open_post(&post)?;
    validate_fresh_price(&post)?;
    let post = post.build_given(member.guest_email);
    let post = save_answer(&state, (post, old)).await?;
    Ok(Json(build_view(&state, post)))
}

#[utoipa::path(delete, path = "/api/v1/posts/{id}/yes", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = PostView, description = "The post waits for the yes again"),
              (status = 403, description = "Only the owner says yes")))]
pub async fn delete_yes(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<PostView>> {
    validate_owner(&member)?;
    let post = find_open_post(&state, &member, id).await?;
    if post.find_yes_step() != YesStep::Given {
        return Ok(Json(build_view(&state, post)));
    }
    let guest = member.guest_email.as_deref();
    if guest.is_some() && post.find_yes_guest() != guest {
        return Err(DomainError::Forbidden(OTHER_YES.to_string()).into());
    }
    validate_rest(&post)?;
    let post = save_new_plan(&state, post.build_asked()).await?;
    Ok(Json(build_view(&state, post)))
}

#[utoipa::path(post, path = "/api/v1/posts/{id}/wish", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")), request_body = WishRequest,
    responses((status = 200, body = PostView, description = "The person who made the post gets the note"),
              (status = 400, description = "The note is empty"),
              (status = 409, description = "The post changed, its day is over, or a different person was first")))]
pub async fn save_wish(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(body): ValidJson<WishRequest>,
) -> ApiResult<Json<PostView>> {
    let post = find_asked_post(&state, &member, (id, body.key)).await?;
    let old = post.find_yes_step();
    if old == YesStep::Given {
        return Err(DomainError::AlreadyExists(OWN_YES.to_string()).into());
    }
    let post = post.build_with_wish(&body.text, member.guest_email)?;
    let post = save_answer(&state, (post, old)).await?;
    Ok(Json(build_view(&state, post)))
}
