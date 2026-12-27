pub mod left_words;

use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use chrono::{DateTime, Utc};
use kilat_core::domain::article::ArticlePart;
use kilat_core::domain::blog::BlogProblem;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_check::list_sentences;
use kilat_core::domain::post_plan::LocalTime;
use kilat_core::domain::post_port::AdReasons;
use kilat_core::domain::post_yes::YesStep;
use serde::Serialize;
use uuid::Uuid;

use super::boards::added_ads::find_open_ad;
use super::build_missing_error;
use super::plan_end::validate_ad_access;
use super::post_allowance::Allowance;
use super::post_setup::load_allowance;
use super::post_source::{has_ad_words, load_reasons};
use super::post_videos::VideoMaker;
use super::posted_days::{list_turns, PostedTurn};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

#[derive(Serialize, utoipa::ToSchema)]
pub struct SendState {
    pub is_sending: bool,
    pub is_late: bool,
    pub is_missed: bool,
    #[serde(rename = "send_problem")]
    pub problem: Option<BlogProblem>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct ArticleView {
    pub parts: Vec<ArticlePart>,
    pub minutes: usize,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct PostView {
    #[serde(flatten)]
    pub post: Post,
    pub changes_left: i64,
    pub sentence_count: usize,
    pub is_price_old: bool,
    pub price_ends_at: Option<DateTime<Utc>>,
    pub plan_time: Option<LocalTime>,
    pub is_due: bool,
    #[serde(flatten)]
    pub send: SendState,
    pub can_remind: bool,
    pub video_maker: VideoMaker,
    pub round: Vec<PostedTurn>,
    pub yes_step: YesStep,
    pub yes_key: Uuid,
    pub article_view: Option<ArticleView>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct AdReading {
    pub has_words: bool,
    pub reasons: Option<AdReasons>,
}

fn build_article_view(post: &Post) -> Option<ArticleView> {
    post.article.is_some().then(|| ArticleView {
        parts: post.list_article_parts(),
        minutes: post.words.count_minutes(),
    })
}

pub fn build_view(state: &AppState, mut post: Post) -> PostView {
    let (yes_step, yes_key) = (post.find_yes_step(), post.build_yes_key());
    let made_from = post.words.clone();
    post.place_words.retain(|row| row.made_from == made_from);
    let is_moved = post.moved.is_some();
    let max_changes = if is_moved {
        0
    } else {
        state.marketing.posts.max_changes
    };
    let changes_left = (max_changes - post.change_count).max(0);
    let now = Utc::now();
    let plan = post.plan.as_ref();
    PostView {
        article_view: build_article_view(&post),
        round: list_turns(&post, now),
        sentence_count: list_sentences(&post.words).len(),
        is_price_old: post.is_price_old(now),
        price_ends_at: post.find_price_end(now),
        plan_time: plan.map(|plan| plan.build_local(now)),
        is_due: post.is_due(now),
        send: SendState {
            is_sending: post.is_sending(now),
            is_late: post.is_day_over(now),
            is_missed: post.is_missed(now),
            problem: post.find_send_problem(),
        },
        can_remind: state.accounts.has_mail && plan.is_some_and(|plan| plan.can_remind),
        video_maker: if is_moved || post.article.is_some() {
            VideoMaker::Closed
        } else {
            state.marketing.post_videos.find_maker()
        },
        post,
        changes_left,
        yes_step,
        yes_key,
    }
}

pub async fn find_open_post(
    state: &AppState,
    member: &WorkspaceMember,
    id: Uuid,
) -> ApiResult<Post> {
    let posts = &state.marketing.posts.find_service()?.posts;
    let found = posts.find_post(member.workspace_id, id).await?;
    let post = found.ok_or_else(|| build_missing_error("post", id))?;
    Ok(post.build_current(Utc::now()))
}

#[utoipa::path(get, path = "/api/v1/posts", tag = "Posts", security(("api_key" = [])),
    responses((status = 200, body = Vec<PostView>, description = "The posts that need an action are first")))]
pub async fn list_posts(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<Vec<PostView>>> {
    let posts = &state.marketing.posts.find_service()?.posts;
    let now = Utc::now();
    let rows = posts.list_posts(member.workspace_id).await?;
    let mut rows: Vec<Post> = rows
        .into_iter()
        .map(|post| post.build_current(now))
        .collect();
    rows.sort_by_key(Post::get_task_order);
    let views = rows.into_iter().map(|post| build_view(&state, post));
    Ok(Json(views.collect()))
}

#[utoipa::path(get, path = "/api/v1/posts/{id}", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = PostView), (status = 404, description = "Not found")))]
pub async fn get_post(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<PostView>> {
    let post = find_open_post(&state, &member, id).await?;
    Ok(Json(build_view(&state, post)))
}

#[utoipa::path(get, path = "/api/v1/posts/allowance", tag = "Posts", security(("api_key" = [])),
    responses((status = 200, body = Allowance)))]
pub async fn get_allowance(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<Allowance>> {
    let allowance = load_allowance(&state, &member).await?;
    let id = member.workspace_id;
    let brand = state.marketing.brands.find_brand(id).await?;
    let has_place = brand.details.website.is_some()
        || (allowance.has_articles && state.marketing.blog.find_link(id).await?.is_some());
    Ok(Json(Allowance {
        has_articles: allowance.has_articles && has_place,
        ..allowance
    }))
}

#[utoipa::path(get, path = "/api/v1/ads/{id}/reasons", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Ad ID")),
    responses((status = 200, body = AdReading), (status = 404, description = "Not found")))]
pub async fn read_ad_reasons(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<AdReading>> {
    state.marketing.posts.find_service()?;
    validate_ad_access(&state, (&member, id)).await?;
    let reader = member.build_reader()?;
    let ad = find_open_ad(&state, reader, id).await?;
    let ad = ad.ok_or_else(|| build_missing_error("ad", id))?;
    let reasons = load_reasons(&state, member.workspace_id, &ad)
        .await
        .unwrap_or_else(|error| {
            tracing::warn!(%id, %error, "The read of an ad failed.");
            None
        });
    Ok(Json(AdReading {
        has_words: has_ad_words(&ad.details),
        reasons,
    }))
}
