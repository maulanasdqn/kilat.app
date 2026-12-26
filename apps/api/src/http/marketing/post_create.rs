use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use kilat_core::domain::article::ArticleWork;
use kilat_core::domain::brand_profile::format_short_text;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::media::is_public_key;
use kilat_core::domain::post::{ChangeRequest, Post, PostProduct, MAX_IDEA};
use kilat_core::domain::post_lesson::PostOpening;
use kilat_core::domain::post_port::PostDraft;
use kilat_core::domain::product_angle::ProductAngle;
use kilat_core::domain::shop::ShopReader;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::build_missing_error;
use super::credits::save_work_end;
use super::post_products::{load_own_products, sort_products, PRODUCT_EMPTY};
use super::post_setup::take_post_slot;
use super::post_source::{has_ad_words, load_example, load_request};
use super::post_subject::{find_first_product, save_own_subject};
use super::posts::{build_view, PostView};
use super::product_wait::load_product_read;
use super::questions::load_question_text;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const START_EMPTY: &str = "Choose an ad, or write what you want to say.";
const AD_EMPTY: &str = "This ad has no words that we can read. Write what you want to say.";

#[derive(Default, Serialize, Deserialize, utoipa::ToSchema)]
pub struct PostRequest {
    pub ad_id: Option<Uuid>,
    pub idea: Option<String>,
    #[serde(default)]
    pub theme: Option<String>,
    #[serde(default)]
    pub question_id: Option<Uuid>,
    pub like_id: Option<Uuid>,
    pub opening: Option<PostOpening>,
    #[serde(default)]
    pub angle: Option<ProductAngle>,
    pub product_id: Option<Uuid>,
    pub product_text: Option<String>,
    pub image_key: Option<String>,
    #[serde(default)]
    pub has_no_price: bool,
    #[serde(default)]
    pub is_article: bool,
}

impl PostRequest {
    fn has_subject(&self) -> bool {
        self.theme.is_some() || self.opening.is_some() || self.question_id.is_some()
    }
}

pub fn build_own_product(
    text: &str,
    image_key: Option<&String>,
) -> Result<PostProduct, DomainError> {
    let text = format_short_text(text, MAX_IDEA);
    let key = image_key.cloned().filter(|key| is_public_key(key));
    if text.is_empty() || key.is_none() {
        return Err(DomainError::InvalidInput(PRODUCT_EMPTY.to_string()));
    }
    Ok(PostProduct {
        title: text,
        image_key: key,
        ..PostProduct::default()
    })
}

pub async fn find_product(
    state: &AppState,
    reader: ShopReader,
    (body, types): (&PostRequest, &[String]),
) -> ApiResult<PostProduct> {
    if let Some(text) = &body.product_text {
        let product = build_own_product(text, body.image_key.as_ref())?;
        return Ok(save_own_subject(state, reader, (product, body.has_no_price)).await?);
    }
    let found = load_own_products(state, reader).await?;
    if found.is_reading {
        return Ok(PostProduct::default());
    }
    let mut own = found;
    let idea = body.idea.as_deref().unwrap_or_default();
    sort_products(&mut own.products, (types, idea));
    own.select_product(body.product_id);
    let wanted = body.image_key.as_deref();
    Ok(find_first_product(state, reader.workspace_id, (own, wanted)).await?)
}

async fn validate_start(
    state: &AppState,
    reader: ShopReader,
    (body, idea): (&PostRequest, Option<&str>),
) -> ApiResult<Vec<String>> {
    if let Some(id) = body.like_id {
        let example = load_example(state, reader.workspace_id, (Some(id), None)).await?;
        example.ok_or_else(|| build_missing_error("post", id))?;
        return Ok(Vec::new());
    }
    let Some(id) = body.ad_id else {
        let error = DomainError::InvalidInput(START_EMPTY.to_string());
        let has_start = idea.is_some() || body.has_subject();
        return has_start.then(Vec::new).ok_or_else(|| error.into());
    };
    let repository = &state.marketing.repository;
    let ad = repository.find_ad(reader.catalog_id, id).await?;
    let ad = ad.ok_or_else(|| build_missing_error("ad", id))?;
    if idea.is_none() && !has_ad_words(&ad.details) {
        return Err(DomainError::InvalidInput(AD_EMPTY.to_string()).into());
    }
    Ok(ad.product_types)
}

pub(super) async fn write_started(
    state: &AppState,
    reader: ShopReader,
    (post, change): (Post, Option<ChangeRequest>),
) -> bool {
    let Some(service) = &state.marketing.posts.service else {
        return false;
    };
    let post = match load_product_read(state, reader, post.clone()).await {
        Ok(post) => post,
        Err(error) => {
            service.save_failed(post, &error).await;
            return false;
        }
    };
    match load_request(state, reader, &post).await {
        Ok((mut request, ad)) => {
            request.change = change.map(|change| (change, post.words.clone()));
            service.write_post(post, (&request, ad.as_ref())).await
        }
        Err(error) => {
            service.save_failed(post, &error).await;
            false
        }
    }
}

pub fn start_writing(
    state: &Arc<AppState>,
    reader: ShopReader,
    (post, change, use_id): (Post, Option<ChangeRequest>, Option<Uuid>),
) {
    let state = state.clone();
    tokio::spawn(async move {
        let is_done = write_started(&state, reader, (post, change)).await;
        save_work_end(&state, (use_id, is_done)).await;
    });
}

pub async fn start_post(
    state: &AppState,
    member: &WorkspaceMember,
    body: &PostRequest,
) -> ApiResult<(Post, Option<Uuid>)> {
    let reader = member.build_reader()?;
    let service = state.marketing.posts.find_service()?;
    let idea = format_short_text(body.idea.as_deref().unwrap_or_default(), MAX_IDEA);
    let idea = (!idea.is_empty()).then_some(idea);
    let question = load_question_text(state, body.question_id).await?;
    let types = validate_start(state, reader, (body, idea.as_deref())).await?;
    let product = find_product(state, reader, (body, &types)).await?;
    let use_id = take_post_slot(state, member, body.is_article).await?;
    let brands = &state.marketing.brands;
    let profile = brands.find_brand(member.workspace_id).await?;
    let draft = PostDraft {
        ad_id: body.ad_id,
        idea,
        theme: question.or_else(|| body.theme.clone()),
        question_id: body.question_id,
        like_id: body.like_id,
        opening: body.opening,
        angle: body.angle,
        product,
        language: profile.find_writing_name().to_string(),
        copy_of: None,
        article: body.is_article.then(ArticleWork::default),
    };
    let posts = &service.posts;
    let post = posts.create_post(member.workspace_id, &draft).await?;
    Ok((post, use_id))
}

#[utoipa::path(post, path = "/api/v1/posts", tag = "Posts", security(("api_key" = [])),
    request_body = PostRequest,
    responses((status = 201, body = PostView), (status = 400, description = "No product, or no words"),
              (status = 402, description = "No posts are left this month")))]
pub async fn create_post(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<PostRequest>,
) -> ApiResult<(StatusCode, Json<PostView>)> {
    let reader = member.build_reader()?;
    let (post, use_id) = start_post(&state, &member, &body).await?;
    start_writing(&state, reader, (post.clone(), None, use_id));
    Ok((StatusCode::CREATED, Json(build_view(&state, post))))
}
