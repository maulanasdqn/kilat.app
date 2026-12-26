use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::Utc;
use futures_util::future::try_join_all;
use kilat_core::domain::ad_fit::AdFit;
use kilat_core::domain::ad_list::AdSort;
use kilat_core::domain::bookmark::{BookmarkKind, SavedRef};
use kilat_core::domain::brand_news::is_live;
use kilat_core::domain::brand_taste::{build_fitting_ads, FitReason};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::PostProduct;
use kilat_core::domain::shop::ShopReader;
use kilat_core::domain::week_idea::{IdeaAd, IdeaSources, WeekIdea, LONG_AD_DAYS};
use serde::Serialize;

use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::marketing::brand_ads::{load_ads, load_taste};
use crate::http::marketing::idea_wait::{load_idea_wait, IdeaWait};
use crate::http::marketing::own_items::load_own_items;
use crate::http::marketing::plan_end::has_open_ads;
use crate::http::marketing::post_products::build_post_product;
use crate::http::marketing::post_setup::load_allowance;
use crate::http::marketing::post_source::has_ad_words;
use crate::http::marketing::results::load_results;
use crate::http::AppState;

const MOST_SAVED: usize = 10;
const LONGEST_KEY: usize = 100;
const WRONG_KEY: &str = "kilat does not know this idea.";

#[derive(Serialize, utoipa::ToSchema)]
pub struct IdeaView {
    #[serde(flatten)]
    pub idea: WeekIdea,
    pub product: Option<PostProduct>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct IdeaPage {
    pub ideas: Vec<IdeaView>,
    pub has_products: bool,
    pub is_reading: bool,
    pub posts_left: i64,
    pub needs_email: bool,
    pub post_credits: Option<i64>,
    pub wait: IdeaWait,
}

async fn load_saved_ads(
    state: &AppState,
    reader: ShopReader,
    saved: Vec<SavedRef>,
) -> ApiResult<Vec<IdeaAd>> {
    let repository = &state.marketing.repository;
    let ids = saved
        .into_iter()
        .filter(|row| row.kind == BookmarkKind::Ad)
        .take(MOST_SAVED);
    let ads = ids.map(|row| repository.find_ad(reader.catalog_id, row.target_id));
    let ads = try_join_all(ads).await?.into_iter().flatten();
    let ads = ads.map(|ad| IdeaAd { ad, is_saved: true });
    Ok(ads.collect())
}

async fn load_idea_ads(state: &AppState, member: &WorkspaceMember) -> ApiResult<Vec<IdeaAd>> {
    if !has_open_ads(state, member).await? {
        return Ok(Vec::new());
    }
    let reader = member.build_reader()?;
    let bookmarks = &state.marketing.boards.bookmarks;
    let saved = bookmarks.list_saved(member.workspace_id).await?;
    let mut ads = load_saved_ads(state, reader, saved).await?;
    let taste = load_taste(state, reader).await?;
    let fit = AdFit::build_brands(&taste.rivals);
    let found = load_ads(state, reader.catalog_id, (AdSort::Running, fit, Vec::new())).await?;
    for row in build_fitting_ads(found, &taste) {
        let is_known = ads.iter().any(|known| known.ad.id == row.ad.id);
        let is_long = row.ad.days_running.is_some_and(|days| days >= LONG_AD_DAYS);
        let is_followed = matches!(row.reason, FitReason::Follows(_));
        if is_followed && is_long && !is_known && is_live(&row.ad) {
            ads.push(IdeaAd {
                ad: row.ad,
                is_saved: false,
            });
        }
    }
    let brand = state.marketing.brands.find_brand(member.workspace_id);
    let brand = brand.await?;
    let left_out = brand.build_left_out();
    ads.retain(|row| has_ad_words(&row.ad.details) && row.is_open(left_out));
    Ok(ads)
}

pub(in crate::http::marketing) async fn load_sources(
    state: &AppState,
    member: &WorkspaceMember,
) -> ApiResult<(IdeaSources, bool)> {
    let posts = &state.marketing.posts.find_service()?.posts;
    let own = load_own_items(state, member.build_reader()?).await?;
    let is_reading = own.is_reading;
    let posts_made = posts.list_posts(member.workspace_id).await?;
    let pictures = own.subject.list_pictures(&posts_made);
    let first = pictures.first();
    let sources = IdeaSources {
        results: load_results(state, member.workspace_id).await?,
        posts: posts_made,
        ads: load_idea_ads(state, member).await?,
        subject: first.and_then(|row| own.subject.build_product(row)),
        pictures,
        hidden: posts.list_hidden_ideas(member.workspace_id).await?,
        products: own.items,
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
    let ideas = sources.list_ideas(Utc::now()).into_iter();
    Ok(Json(IdeaPage {
        ideas: ideas.map(build_view).collect(),
        has_products: !sources.products.is_empty(),
        is_reading,
        posts_left: allowance.count_open_posts(),
        needs_email: allowance.needs_email(),
        post_credits: credits.map(|line| line.post),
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
    responses((status = 204, description = "This idea does not come back for four weeks")))]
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
