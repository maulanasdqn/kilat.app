use crate::add_body_rules;
use crate::http::body_rules::{
    build_line_rule, build_long_rule, build_name_rule, build_uuid_rule, LIST_LIMIT,
};
use crate::http::valid_json::ValidJson;
use std::sync::Arc;
use zod_rs::prelude::*;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::Utc;
use kilat_core::domain::brand_pictures::set_batch_pictures;
use kilat_core::domain::brand_profile::format_short_text;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::{PostProduct, MAX_IDEA};
use kilat_core::domain::post_batch::{BatchIdea, BatchRow, PostBatch, RowState, MOST_ROWS};
use kilat_core::domain::post_picture::PostPicture;
use serde::Deserialize;

use super::batch_view::{build_batch_view, BatchView};
use super::batch_writer::start_batch_work;
use super::own_items::{load_own_items, OwnItems};
use super::post_plans::load_shown_zone;
use super::post_products::build_post_product;
use super::post_setup::load_allowance;
use super::post_subject::load_brand_pictures;
use super::results::ZoneQuery;
use super::write_stop::CONFIRM_FIRST;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

pub const STILL_WRITING: &str = "kilat writes your posts now. Wait until they are ready.";
const WRONG_COUNT: &str = "Choose one to five ideas.";
const MISSING_ROW: &str = "This post is not in your week.";
const FEW_CREDITS: &str = "You do not have credits for all of these ideas. Remove one.";
const LONGEST_TITLE: usize = 200;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct BatchRequest {
    pub ideas: Vec<BatchIdea>,
}

fn build_idea_rules() -> ObjectSchema {
    object()
        .field("title", build_long_rule())
        .optional_field("ad_id", build_uuid_rule())
        .optional_field("idea", build_long_rule())
        .optional_field("theme", build_line_rule())
        .optional_field("like_id", build_uuid_rule())
        .optional_field("opening", build_name_rule())
        .optional_field("product_id", build_uuid_rule())
        .optional_field("image_key", build_line_rule())
        .optional_field("question_id", build_uuid_rule())
        .optional_field("angle", build_name_rule())
        .optional_field("has_cards", boolean())
}

add_body_rules! {
    BatchRequest => object().field("ideas", array(build_idea_rules()).max(LIST_LIMIT));
}

fn build_clean_idea(idea: &BatchIdea) -> BatchIdea {
    let format_part = |text: &Option<String>| {
        let text = format_short_text(text.as_deref().unwrap_or_default(), MAX_IDEA);
        (!text.is_empty()).then_some(text)
    };
    BatchIdea {
        title: format_short_text(&idea.title, LONGEST_TITLE),
        idea: format_part(&idea.idea),
        theme: format_part(&idea.theme),
        ..idea.clone()
    }
}

fn find_idea_product(
    own: &OwnItems,
    (pictures, idea): (&[PostPicture], &BatchIdea),
) -> Option<PostProduct> {
    let mut items = own.items.iter();
    let found = items.find(|product| Some(product.id) == idea.product_id);
    let product = found.map(build_post_product);
    let mut rows = pictures.iter();
    let picture = rows.find(|row| idea.image_key.as_ref() == Some(&row.image_key));
    product.or_else(|| own.subject.build_product(picture?))
}

async fn validate_batch(
    state: &AppState,
    member: &WorkspaceMember,
    ideas: &[BatchIdea],
) -> Result<(), DomainError> {
    let count = ideas.len();
    if count == 0 || count > MOST_ROWS {
        return Err(DomainError::InvalidInput(WRONG_COUNT.to_string()));
    }
    let allowance = load_allowance(state, member).await?;
    let rows: Vec<bool> = ideas.iter().map(|idea| idea.has_cards).collect();
    if rows.contains(&true) && allowance.count_open_work(&rows) < count {
        return Err(DomainError::QuotaExceeded(FEW_CREDITS.to_string()));
    }
    let left = allowance.count_open_posts();
    if usize::try_from(left).is_ok_and(|left| left < count) {
        let text = match left {
            _ if allowance.needs_email() => CONFIRM_FIRST.to_string(),
            0 => "You have no credits for a post now.".to_string(),
            1 => "You have credits for 1 post. Choose one idea.".to_string(),
            left => format!("You have credits for {left} posts. Remove some ideas."),
        };
        return Err(DomainError::QuotaExceeded(text));
    }
    Ok(())
}

#[utoipa::path(post, path = "/api/v1/plan/writing", tag = "Posts", security(("api_key" = [])),
    request_body = BatchRequest,
    responses((status = 202, description = "kilat writes the posts one after the other"),
              (status = 402, description = "There are more ideas than credits"),
              (status = 409, description = "kilat writes the last posts now")))]
pub async fn start_post_batch(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<BatchRequest>,
) -> ApiResult<StatusCode> {
    let posts = &state.marketing.posts.find_service()?.posts;
    validate_batch(&state, &member, &body.ideas).await?;
    let own = load_own_items(&state, member.build_reader()?).await?;
    let pictures = load_brand_pictures(&state, (member.workspace_id, &own.subject)).await?;
    let mut ideas = body.ideas;
    set_batch_pictures(&mut ideas, &pictures);
    let rows = ideas.into_iter().map(|idea| BatchRow {
        product: find_idea_product(&own, (&pictures, &idea)),
        idea: build_clean_idea(&idea),
        ..BatchRow::default()
    });
    let batch = PostBatch {
        workspace_id: member.workspace_id,
        person_id: member.person_id,
        rows: rows.collect(),
        is_open: true,
        moved_at: Utc::now(),
        seen_at: Some(Utc::now()),
        weekly: None,
    };
    if !posts.start_batch(&batch).await? {
        return Err(DomainError::AlreadyExists(STILL_WRITING.to_string()).into());
    }
    let rows = batch.rows.into_iter().enumerate().collect();
    start_batch_work(&state, member, rows);
    Ok(StatusCode::ACCEPTED)
}

#[utoipa::path(get, path = "/api/v1/plan/writing", tag = "Posts", security(("api_key" = [])),
    params(ZoneQuery),
    responses((status = 200, body = Option<BatchView>,
        description = "The posts of the last week that kilat wrote, or nothing")))]
pub async fn read_post_batch(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Query(query): Query<ZoneQuery>,
) -> ApiResult<Json<Option<BatchView>>> {
    let posts = &state.marketing.posts.find_service()?.posts;
    let Some(batch) = posts.find_batch(member.workspace_id).await? else {
        return Ok(Json(None));
    };
    let zone = load_shown_zone(&state, &member, query.time_zone).await?;
    let view = build_batch_view(&state, &member, (batch, zone)).await?;
    Ok(Json(Some(view)))
}

#[utoipa::path(post, path = "/api/v1/plan/writing/seen", tag = "Posts",
    security(("api_key" = [])),
    responses((status = 204, description = "The person looks at the page now, so kilat sends no email")))]
pub async fn save_batch_reader(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<StatusCode> {
    let posts = &state.marketing.posts.find_service()?.posts;
    posts
        .save_batch_seen(member.workspace_id, Utc::now())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path = "/api/v1/plan/writing/{place}", tag = "Posts",
    security(("api_key" = [])),
    params(("place" = usize, Path, description = "The place of the post in the week")),
    responses((status = 202, description = "kilat tries this post again"),
              (status = 409, description = "kilat writes the other posts now")))]
pub async fn start_batch_row(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(place): Path<usize>,
) -> ApiResult<StatusCode> {
    let build_missing = || DomainError::NotFound(MISSING_ROW.to_string());
    let posts = &state.marketing.posts.find_service()?.posts;
    let batch = posts.find_batch(member.workspace_id).await?;
    let batch = batch.ok_or_else(build_missing)?;
    let row = batch.rows.get(place).cloned().ok_or_else(build_missing)?;
    if let Some(id) = row.post_id {
        let post = posts.find_post(member.workspace_id, id).await?;
        let post = post.ok_or_else(build_missing)?.build_current(Utc::now());
        if RowState::build_post(&post) != RowState::Failed {
            return Ok(StatusCode::ACCEPTED);
        }
    }
    if !posts.open_batch(member.workspace_id, Utc::now()).await? {
        return Err(DomainError::AlreadyExists(STILL_WRITING.to_string()).into());
    }
    start_batch_work(&state, member, vec![(place, row)]);
    Ok(StatusCode::ACCEPTED)
}
