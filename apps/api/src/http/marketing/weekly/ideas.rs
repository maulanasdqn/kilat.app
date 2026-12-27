use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::Utc;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::PostProduct;
use kilat_core::domain::week_idea::{IdeaSources, WeekIdea};
use serde::Serialize;

use super::idea_ads::load_idea_ads;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::marketing::brand_follows::has_follow_room;
use crate::http::marketing::idea_wait::{load_idea_wait, IdeaWait};
use crate::http::marketing::own_items::load_own_items;
use crate::http::marketing::plan_end::has_open_ads;
use crate::http::marketing::post_products::build_post_product;
use crate::http::marketing::post_setup::load_allowance;
use crate::http::marketing::questions::load_open_questions;
use crate::http::marketing::results::load_results;
use crate::http::AppState;

const LONGEST_KEY: usize = 100;
const WRONG_KEY: &str = "kilat does not know this idea.";

#[derive(Serialize, utoipa::ToSchema)]
pub struct IdeaView {
    #[serde(flatten)]
    pub idea: WeekIdea,
    pub product: Option<PostProduct>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct IdeaBrand {
    pub has_products: bool,
    pub must_add_picture: bool,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct IdeaPage {
    pub ideas: Vec<IdeaView>,
    #[serde(flatten)]
    pub brand: IdeaBrand,
    pub is_reading: bool,
    pub posts_left: i64,
    pub needs_email: bool,
    pub post_credits: Option<i64>,
    pub card_credits: Option<i64>,
    pub credits_left: Option<i64>,
    pub wait: IdeaWait,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct IdeaNext {
    pub ideas: usize,
    pub must_add_picture: bool,
    pub can_follow: bool,
}

pub(super) async fn load_idea_next(
    state: &AppState,
    (member, sources): (&WorkspaceMember, &IdeaSources),
) -> Result<IdeaNext, DomainError> {
    Ok(IdeaNext {
        ideas: sources.list_post_ideas(Utc::now()).len(),
        must_add_picture: sources.must_add_picture,
        can_follow: has_follow_room(state, member).await?,
    })
}

pub(in crate::http::marketing) async fn load_sources(
    state: &AppState,
    member: &WorkspaceMember,
) -> ApiResult<(IdeaSources, bool)> {
    let posts = &state.marketing.posts.find_service()?.posts;
    let own = load_own_items(state, member.build_reader()?).await?;
    let is_reading = own.is_reading;
    let products = own.items.into_iter();
    let products: Vec<_> = products.filter(|row| row.details.is_open()).collect();
    let posts_made = posts.list_posts(member.workspace_id).await?;
    let pictures = own.subject.list_pictures(&posts_made);
    let first = pictures.first();
    let is_open = has_open_ads(state, member).await?;
    let (ads, questions) = if is_open {
        let ads = load_idea_ads(state, member).await?;
        (ads, load_open_questions(state, member.workspace_id).await?)
    } else {
        (Vec::new(), Vec::new())
    };
    let has_text = !own.subject.words.text.is_empty();
    let is_bare = products.is_empty() && pictures.is_empty();
    let sources = IdeaSources {
        must_add_picture: is_bare && has_text && !is_reading,
        results: load_results(state, member.workspace_id).await?,
        posts: posts_made,
        ads,
        questions,
        subject: first.and_then(|row| own.subject.build_product(row)),
        brand_name: own.subject.name.clone(),
        is_told: own.subject.website.is_empty(),
        pictures,
        hidden: posts.list_hidden_ideas(member.workspace_id).await?,
        products,
    };
    Ok((sources, is_reading))
}

pub(in crate::http::marketing) fn find_idea_product(
    sources: &IdeaSources,
    idea: &WeekIdea,
) -> Option<PostProduct> {
    let mut products = sources.products.iter();
    let found = products.find(|product| Some(product.id) == idea.product_id);
    let product = found.map(build_post_product);
    let build_subject = || {
        let subject = sources.subject.clone()?;
        Some(match &idea.picture {
            Some(picture) => picture.build_shown(subject),
            None => subject,
        })
    };
    product.or_else(build_subject)
}

#[utoipa::path(get, path = "/api/v1/plan/ideas", tag = "Posts", security(("api_key" = [])),
    responses((status = 200, body = IdeaPage,
        description = "Up to four ideas for the week. Each idea has the fact that it comes from")))]
pub async fn list_week_ideas(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<IdeaPage>> {
    let allowance = load_allowance(&state, &member).await?;
    let (sources, is_reading) = load_sources(&state, &member).await?;
    let build_view = |idea: WeekIdea| IdeaView {
        product: find_idea_product(&sources, &idea),
        idea,
    };
    let credits = allowance.credits.as_ref();
    let ideas = if allowance.count_open_work(&[true]) > 0 {
        sources.list_ideas(Utc::now())
    } else {
        sources.list_post_ideas(Utc::now())
    };
    Ok(Json(IdeaPage {
        ideas: ideas.into_iter().map(build_view).collect(),
        brand: IdeaBrand {
            has_products: !sources.products.is_empty(),
            must_add_picture: sources.must_add_picture,
        },
        is_reading,
        posts_left: allowance.count_open_posts(),
        needs_email: allowance.needs_email(),
        post_credits: credits.map(|line| line.post),
        card_credits: credits.map(|line| line.carousel),
        credits_left: credits.map(|line| line.left),
        wait: load_idea_wait(&state, &member, &allowance).await?,
    }))
}

fn validate_key(key: &str) -> Result<(), DomainError> {
    let is_known = key == "subject" || key.contains(':');
    if is_known && key.len() <= LONGEST_KEY {
        return Ok(());
    }
    Err(DomainError::InvalidInput(WRONG_KEY.to_string()))
}

#[utoipa::path(delete, path = "/api/v1/plan/ideas/{key}", tag = "Posts", security(("api_key" = [])),
    params(("key" = String, Path, description = "The key of the idea")),
    responses((status = 204, description = "This idea does not come back")))]
pub async fn hide_week_idea(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(key): Path<String>,
) -> ApiResult<StatusCode> {
    validate_key(&key)?;
    let posts = &state.marketing.posts.find_service()?.posts;
    posts.hide_idea(member.workspace_id, &key).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(put, path = "/api/v1/plan/ideas/{key}", tag = "Posts", security(("api_key" = [])),
    params(("key" = String, Path, description = "The key of the idea")),
    responses((status = 204, description = "kilat can show this idea again")))]
pub async fn restore_week_idea(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(key): Path<String>,
) -> ApiResult<StatusCode> {
    validate_key(&key)?;
    let posts = &state.marketing.posts.find_service()?.posts;
    posts.restore_idea(member.workspace_id, &key).await?;
    Ok(StatusCode::NO_CONTENT)
}
