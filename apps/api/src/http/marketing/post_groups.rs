use std::sync::Arc;

use axum::extract::{Query, State};
use axum::Json;
use chrono::Utc;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post_list::{PostCounts, PostGroup, PostSearch, WentOut};
use kilat_core::domain::top_post::{list_top_posts, TopResult};
use serde::{Deserialize, Serialize};

use super::posts::{build_view, PostView};
use super::results::load_results;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const MOST_POSTS: usize = 5_000;

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct GroupQuery {
    pub group: Option<PostGroup>,
    #[serde(default)]
    pub q: String,
    pub max: usize,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct PostRow {
    #[serde(flatten)]
    pub post: PostView,
    pub went_out: Option<WentOut>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct TopPost {
    #[serde(flatten)]
    pub post: PostView,
    pub top: TopResult,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct PostGroupView {
    pub group: PostGroup,
    pub counts: PostCounts,
    pub has_more: bool,
    pub top: Vec<TopPost>,
    pub posts: Vec<PostRow>,
}

async fn load_top_posts(
    state: &AppState,
    member: &WorkspaceMember,
) -> Result<Vec<TopPost>, DomainError> {
    let now = Utc::now();
    let results = load_results(state, member.workspace_id).await?;
    let rows = list_top_posts(&results, now).into_iter();
    let rows = rows.map(|(post, top)| TopPost {
        post: build_view(state, post.clone().build_current(now)),
        top,
    });
    Ok(rows.collect())
}

#[utoipa::path(get, path = "/api/v1/posts/groups", tag = "Posts", security(("api_key" = [])),
    params(GroupQuery),
    responses((status = 200, body = PostGroupView, description = "One group of posts and the number of posts in each group")))]
pub async fn list_post_group(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Query(query): Query<GroupQuery>,
) -> ApiResult<Json<PostGroupView>> {
    let posts = &state.marketing.posts.find_service()?.posts;
    let search = PostSearch::parse(&query.q);
    let counts = posts.count_groups(member.workspace_id, &search).await?;
    let group = query.group.unwrap_or_else(|| counts.find_first_group());
    let max = query.max.min(MOST_POSTS);
    let owner = member.workspace_id;
    let rows = posts.list_group(owner, (group, &search), max).await?;
    let top = if group == PostGroup::WentOut && query.q.trim().is_empty() {
        load_top_posts(&state, &member).await?
    } else {
        Vec::new()
    };
    let now = Utc::now();
    let has_more = rows.len() < counts.count_group(group) && max < MOST_POSTS;
    let rows = rows.into_iter().map(|post| PostRow {
        went_out: post.find_went_out(),
        post: build_view(&state, post.build_current(now)),
    });
    Ok(Json(PostGroupView {
        group,
        counts,
        has_more,
        top,
        posts: rows.collect(),
    }))
}
