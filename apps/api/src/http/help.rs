use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use axum::Router;
use kilat_core::application::help_mail::{HelpNote, HelpPost};
use kilat_core::domain::brand_profile::format_long_text;
use kilat_core::domain::error::DomainError;
use serde::Deserialize;
use uuid::Uuid;

use super::access::load_signed_in;
use super::device_routes::find_device_name;
use super::error::ApiResult;
use super::AppState;
use crate::add_body_rules;
use crate::http::body_rules::build_link_rule;
use crate::http::body_rules::build_long_rule;
use crate::http::body_rules::build_uuid_rule;
use zod_rs::prelude::*;

const MAX_TEXT: usize = 2_000;
const MAX_PAGE: usize = 200;
const MAX_NOTES: u32 = 5;
const EMPTY_TEXT: &str = "Write what went wrong first.";
const CLOSED: &str = "kilat cannot send your words yet. Try again later.";

#[derive(Deserialize, utoipa::ToSchema)]
pub struct HelpRequest {
    pub text: String,
    #[serde(default)]
    pub post_id: Option<Uuid>,
    #[serde(default)]
    pub page: Option<String>,
}

add_body_rules! {
    HelpRequest => object().field("text", build_long_rule()).optional_field("post_id", build_uuid_rule()).optional_field("page", build_link_rule());
}

fn is_page(page: &str) -> bool {
    page.starts_with('/') && page.len() <= MAX_PAGE && !page.contains(char::is_whitespace)
}

pub fn build_routes() -> Router<Arc<AppState>> {
    Router::new().route("/account/help", post(send_help))
}

async fn find_help_post(
    state: &AppState,
    (workspace_id, id): (Uuid, Option<Uuid>),
) -> Result<Option<HelpPost>, DomainError> {
    let (Some(id), Some(service)) = (id, &state.marketing.posts.service) else {
        return Ok(None);
    };
    let Some(post) = service.posts.find_post(workspace_id, id).await? else {
        return Ok(None);
    };
    let scenes = &state.marketing.post_videos.scenes;
    let video = scenes.find_scenes(workspace_id, id).await?;
    let file = video.and_then(|video| video.file);
    Ok(Some(HelpPost {
        id: id.to_string(),
        title: post.get_title().to_string(),
        problem: post.problem.or_else(|| file?.problem),
    }))
}

#[utoipa::path(post, path = "/api/v1/account/help", tag = "Account", request_body = HelpRequest,
    responses((status = 204, description = "A person gets the words by email"),
              (status = 400, description = "The words are empty"),
              (status = 429, description = "Too many messages in a short time"),
              (status = 503, description = "No address for help is set")))]
pub async fn send_help(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    ValidJson(request): ValidJson<HelpRequest>,
) -> ApiResult<StatusCode> {
    let signed_in = load_signed_in(&headers, &state).await?;
    let support = state.accounts.support_email.as_deref();
    let support = support.filter(|_| state.accounts.has_mail);
    let support = support.ok_or_else(|| DomainError::NotConfigured(CLOSED.to_string()))?;
    let text = format_long_text(&request.text, MAX_TEXT);
    if text.is_empty() {
        return Err(DomainError::InvalidInput(EMPTY_TEXT.to_string()).into());
    }
    let key = format!("help:{}", signed_in.person.id);
    if !state.accounts.tries.try_take(&key, MAX_NOTES) {
        return Err(DomainError::TooManyTries.into());
    }
    let workspace_id = signed_in.tenant.id;
    let brand = state.marketing.brands.find_brand(workspace_id).await?;
    let note = HelpNote {
        text,
        email: signed_in.person.email,
        brand: brand.details.name,
        device: find_device_name(&headers),
        page: request.page.filter(|page| is_page(page)),
        post: find_help_post(&state, (workspace_id, request.post_id)).await?,
    };
    let mail = note.build_mail(support);
    state.accounts.service.send_mail(&mail).await?;
    Ok(StatusCode::NO_CONTENT)
}
