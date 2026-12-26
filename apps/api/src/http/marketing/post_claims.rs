use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use chrono::Utc;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::{Post, PostClaim, PostProof, PostWords};
use kilat_core::domain::post_check::replace_sentence;
use kilat_core::domain::sentences::split_sentences;
use serde::Deserialize;
use uuid::Uuid;

use super::post_checks::find_ready_post;
use super::post_edits::save_words;
use super::post_review::rule::validate_send;
use super::posts::{build_view, PostView};
use crate::add_body_rules;
use crate::http::access::WorkspaceMember;
use crate::http::body_rules::build_link_rule;
use crate::http::body_rules::build_long_rule;
use crate::http::body_rules::build_name_rule;
use crate::http::error::ApiResult;
use crate::http::AppState;
use zod_rs::prelude::*;

const MAX_LINK: usize = 500;
const CLAIM_GONE: &str = "This sentence is not in the post now.";
const BAD_LINK: &str = "Write a link that starts with https://.";
const NEEDS_LINK: &str = "Add a link for this sentence, change it or remove it.";
const OLD_PRICE: &str =
    "The price in your shop is different now. Use the new price or remove the sentence.";
const PRICE_LATE: &str = "kilat must read the price in your shop again. Load this page again.";
const OPEN_CLAIM: &str = "Check the sentence with no source first.";
const OPEN_VIDEO: &str = "Check the price in your video first.";

#[derive(Clone, Copy, PartialEq, Eq, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ClaimChoice {
    True,
    Proof,
    Remove,
    Yes,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct ClaimRequest {
    pub sentence: String,
    pub choice: ClaimChoice,
    pub link: Option<String>,
}

add_body_rules! {
    ClaimRequest => build_claim_rules();
}

fn build_first_line(words: PostWords) -> PostWords {
    if !words.first_line.is_empty() {
        return words;
    }
    let sentences = split_sentences(&words.text);
    let first = sentences.first().cloned().unwrap_or_default();
    PostWords {
        text: replace_sentence(&words, &first, "").text,
        first_line: first,
        last_line: words.last_line,
    }
}

fn read_link(link: Option<&String>) -> Result<String, DomainError> {
    let link = link.map(|link| link.trim().to_string()).unwrap_or_default();
    let has_web_start = link.starts_with("https://") || link.starts_with("http://");
    let is_valid = has_web_start && link.contains('.') && link.len() <= MAX_LINK;
    let error = || DomainError::InvalidInput(BAD_LINK.to_string());
    is_valid.then_some(link).ok_or_else(error)
}

pub fn read_proof(
    body: &ClaimRequest,
    claim: &PostClaim,
) -> Result<Option<PostProof>, DomainError> {
    let build = |link| PostProof {
        sentence: body.sentence.clone(),
        link,
    };
    match body.choice {
        ClaimChoice::Proof if claim.price.is_some() => {
            Err(DomainError::InvalidInput(OLD_PRICE.to_string()))
        }
        ClaimChoice::Proof => Ok(Some(build(Some(read_link(body.link.as_ref())?)))),
        ClaimChoice::Yes if claim.can_accept() => Ok(Some(build(None))),
        ClaimChoice::Yes => Err(DomainError::InvalidInput(NEEDS_LINK.to_string())),
        ClaimChoice::True | ClaimChoice::Remove => Ok(None),
    }
}

#[utoipa::path(post, path = "/api/v1/posts/{id}/claims", tag = "Posts",
    security(("api_key" = [])), request_body = ClaimRequest,
    params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = PostView), (status = 404, description = "No such sentence")))]
pub async fn save_claim(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(body): ValidJson<ClaimRequest>,
) -> ApiResult<Json<PostView>> {
    let mut post = find_ready_post(&state, &member, id).await?;
    let mut claims = post.claims.iter();
    let claim = claims.find(|claim| claim.sentence == body.sentence);
    let claim = claim.ok_or_else(|| DomainError::NotFound(CLAIM_GONE.to_string()))?;
    let new = match body.choice {
        ClaimChoice::Proof | ClaimChoice::Yes => body.sentence.clone(),
        ClaimChoice::Remove => String::new(),
        ClaimChoice::True => claim.true_sentence.clone().unwrap_or_default(),
    };
    let proof = read_proof(&body, claim)?;
    if body.choice == ClaimChoice::Yes && claim.price.is_some() {
        post.product.price_read_at = Some(Utc::now());
    }
    post.proofs.extend(proof);
    let post = post.build_new_sentence(&body.sentence, &new);
    let words = replace_sentence(&post.words, &body.sentence, &new);
    let words = post.build_words(&build_first_line(words))?;
    save_words(&state, member.build_reader()?, (post, words)).await
}

pub fn validate_open_post(post: &Post) -> Result<(), DomainError> {
    let problem = if !post.claims.is_empty() || post.words.is_empty() {
        OPEN_CLAIM
    } else if post.has_open_claim() {
        OPEN_VIDEO
    } else {
        return Ok(());
    };
    Err(DomainError::InvalidInput(problem.to_string()))
}

pub fn validate_fresh_price(post: &Post) -> Result<(), DomainError> {
    if post.is_price_old(Utc::now()) {
        return Err(DomainError::InvalidInput(PRICE_LATE.to_string()));
    }
    Ok(())
}

#[utoipa::path(post, path = "/api/v1/posts/{id}/used", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = PostView), (status = 400, description = "A sentence has no source")))]
pub async fn save_used(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<PostView>> {
    let post = find_ready_post(&state, &member, id).await?;
    validate_send(&state, &member, &post).await?;
    validate_open_post(&post)?;
    validate_fresh_price(&post)?;
    let used = Post {
        used_at: Some(Utc::now()),
        problem: None,
        ..post
    };
    let posts = &state.marketing.posts.find_service()?.posts;
    posts.save_post(&used).await?;
    Ok(Json(build_view(&state, used)))
}

pub fn build_claim_rules() -> ObjectSchema {
    object()
        .field("sentence", build_long_rule())
        .field("choice", build_name_rule())
        .optional_field("link", build_link_rule())
}
