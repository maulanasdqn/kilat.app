mod answer;
mod files;

use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::yes_guest::YesLink;
use kilat_core::infrastructure::secret_token::build_token_hash;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use zod_rs::prelude::*;

use super::super::posts::PostView;
use super::yes::{delete_yes, list_asked, save_wish, save_yes, AskedPost, WishRequest, YesRequest};
use crate::add_body_rules;
use crate::http::access::WorkspaceMember;
use crate::http::body_rules::{build_line_rule, build_long_rule, build_uuid_rule};
use crate::http::error::ApiResult;
use crate::http::team::find_brand_name;
use crate::http::valid_json::ValidJson;
use crate::http::AppState;

const OLD_LINK: &str = "This link does not work any more. Open the last email about a post.";

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct CodeRequest {
    pub code: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct LinkPostRequest {
    pub code: String,
    pub id: Uuid,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct LinkYesRequest {
    pub code: String,
    pub id: Uuid,
    pub key: Uuid,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct LinkWishRequest {
    pub code: String,
    pub id: Uuid,
    pub key: Uuid,
    pub text: String,
}

add_body_rules! {
    CodeRequest => object().field("code", build_line_rule());
    LinkPostRequest => object().field("code", build_line_rule()).field("id", build_uuid_rule());
    LinkYesRequest => object().field("code", build_line_rule()).field("id", build_uuid_rule())
        .field("key", build_uuid_rule());
    LinkWishRequest => object().field("code", build_line_rule()).field("id", build_uuid_rule())
        .field("key", build_uuid_rule()).field("text", build_long_rule());
}

#[derive(Deserialize, utoipa::IntoParams)]
pub struct CodeQuery {
    pub code: String,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct LinkPosts {
    pub brand_name: Option<String>,
    pub posts: Vec<AskedPost>,
}

pub fn build_link_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/yes/open", post(list_link_posts))
        .route("/yes/given", post(save_link_yes))
        .route("/yes/back", post(delete_link_yes))
        .route("/yes/wish", post(save_link_wish))
        .route("/yes/stop", post(stop_link))
        .route("/yes/start", post(start_link))
        .route("/yes/post", post(answer::find_link_post))
        .merge(files::build_file_routes())
}

async fn find_link(state: &AppState, code: &str) -> Result<YesLink, DomainError> {
    let hash = build_token_hash(code);
    let link = state.accounts.guests.find_yes_link(&hash).await?;
    link.ok_or_else(|| DomainError::NotFound(OLD_LINK.to_string()))
}

async fn load_member(state: &AppState, code: &str) -> Result<WorkspaceMember, DomainError> {
    let link = find_link(state, code).await?;
    Ok(WorkspaceMember::build_link(&link, state))
}

#[utoipa::path(post, path = "/api/v1/yes/open", tag = "Posts", request_body = CodeRequest,
    responses((status = 200, body = LinkPosts, description = "The posts that wait for the person who has this link. No login"),
              (status = 404, description = "The link is old, or the owner removed the person")))]
pub async fn list_link_posts(
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<CodeRequest>,
) -> ApiResult<Json<LinkPosts>> {
    let member = load_member(&state, &body.code).await?;
    let brand_name = find_brand_name(&state, member.workspace_id).await?;
    let found = list_asked(member, State(state)).await?.0;
    Ok(Json(LinkPosts {
        brand_name,
        posts: found.posts,
    }))
}

#[utoipa::path(post, path = "/api/v1/yes/given", tag = "Posts", request_body = LinkYesRequest,
    responses((status = 200, body = PostView, description = "The post goes out on its day"),
              (status = 404), (status = 409, description = "The post changed, or its day is over")))]
pub async fn save_link_yes(
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<LinkYesRequest>,
) -> ApiResult<Json<PostView>> {
    let member = load_member(&state, &body.code).await?;
    let wanted = ValidJson(YesRequest { key: body.key });
    save_yes(member, State(state), Path(body.id), wanted).await
}

#[utoipa::path(post, path = "/api/v1/yes/back", tag = "Posts", request_body = LinkPostRequest,
    responses((status = 200, body = PostView, description = "The post waits again"), (status = 404),
              (status = 403, description = "A different person said yes")))]
pub async fn delete_link_yes(
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<LinkPostRequest>,
) -> ApiResult<Json<PostView>> {
    let member = load_member(&state, &body.code).await?;
    delete_yes(member, State(state), Path(body.id)).await
}

#[utoipa::path(post, path = "/api/v1/yes/wish", tag = "Posts", request_body = LinkWishRequest,
    responses((status = 200, body = PostView, description = "The person who made the post gets the note"),
              (status = 404), (status = 409, description = "The post changed")))]
pub async fn save_link_wish(
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<LinkWishRequest>,
) -> ApiResult<Json<PostView>> {
    let member = load_member(&state, &body.code).await?;
    let (key, text) = (body.key, body.text);
    let wanted = ValidJson(WishRequest { key, text });
    save_wish(member, State(state), Path(body.id), wanted).await
}

async fn save_stop(state: &AppState, code: &str, is_stopped: bool) -> ApiResult<StatusCode> {
    let link = find_link(state, code).await?;
    if let Some(id) = link.guest_id {
        let guests = &state.accounts.guests;
        guests.save_guest_stop(id, is_stopped).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path = "/api/v1/yes/stop", tag = "Posts", params(CodeQuery),
    responses((status = 204, description = "This person gets no more emails about posts"), (status = 404)))]
pub async fn stop_link(
    State(state): State<Arc<AppState>>,
    Query(query): Query<CodeQuery>,
) -> ApiResult<StatusCode> {
    save_stop(&state, &query.code, true).await
}

#[utoipa::path(post, path = "/api/v1/yes/start", tag = "Posts", params(CodeQuery),
    responses((status = 204, description = "This person gets the emails again"), (status = 404)))]
pub async fn start_link(
    State(state): State<Arc<AppState>>,
    Query(query): Query<CodeQuery>,
) -> ApiResult<StatusCode> {
    save_stop(&state, &query.code, false).await
}

#[derive(utoipa::OpenApi)]
#[openapi(paths(
    list_link_posts,
    save_link_yes,
    delete_link_yes,
    save_link_wish,
    answer::find_link_post,
    files::read_link_price,
    files::find_link_video,
    files::read_link_video,
    files::read_link_file,
    files::read_link_card,
    stop_link,
    start_link
))]
pub struct YesLinkDoc;
