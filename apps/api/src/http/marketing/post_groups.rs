use std::sync::Arc;

use axum::extract::{Query, State};
use axum::Json;
use chrono::Utc;
use kilat_core::domain::post_list::{PostCounts, PostGroup, PostSearch, WentOut};
use serde::{Deserialize, Serialize};

use super::posts::{build_view, PostView};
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
pub struct PostGroupView {
    pub group: PostGroup,
    pub counts: PostCounts,
    pub has_more: bool,
    pub posts: Vec<PostRow>,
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
        posts: rows.collect(),
    }))
}
