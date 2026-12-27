use std::sync::Arc;

use axum::extract::State;
use axum::Json;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post_yes::YesStep;
use kilat_core::domain::team::find_owner;
use serde::Serialize;

use super::super::super::posts::find_open_post;
use super::super::yes::{build_asked, AskedPost};
use super::{load_member, LinkPostRequest};
use crate::http::error::ApiResult;
use crate::http::valid_json::ValidJson;
use crate::http::AppState;

const FREE_POST: &str = "This post does not wait for a yes any more.";

#[derive(Serialize, utoipa::ToSchema)]
pub struct LinkAnswer {
    pub asked: AskedPost,
    pub person: Option<String>,
    pub is_own: bool,
}

#[utoipa::path(post, path = "/api/v1/yes/post", tag = "Posts", request_body = LinkPostRequest,
    responses((status = 200, body = LinkAnswer, description = "The post now, and the person who answered first. A guest does not get the words of a note"),
              (status = 404, description = "The link is old, or the post needs no yes")))]
pub async fn find_link_post(
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<LinkPostRequest>,
) -> ApiResult<Json<LinkAnswer>> {
    let member = load_member(&state, &body.code).await?;
    let post = find_open_post(&state, &member, body.id).await?;
    let step = post.find_yes_step();
    if step == YesStep::Free {
        return Err(DomainError::NotFound(FREE_POST.to_string()).into());
    }
    let people = state
        .accounts
        .service
        .list_team(member.workspace_id)
        .await?;
    let is_answered = matches!(step, YesStep::Change | YesStep::Given);
    let guest = post.find_yes_guest();
    let owner = || find_owner(&people).map(|person| person.email.clone());
    let person = guest.map(String::from).or_else(owner);
    Ok(Json(LinkAnswer {
        is_own: is_answered && guest == member.guest_email.as_deref(),
        person: person.filter(|_| is_answered),
        asked: build_asked(&state, (&member, &people), post),
    }))
}
