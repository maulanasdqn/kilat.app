use chrono::{DateTime, Utc};
use chrono_tz::Tz;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::{Post, PostState};
use kilat_core::domain::post_place::PostPlace;
use kilat_core::domain::post_plan::{build_local_time, LocalTime};
use serde::Serialize;
use uuid::Uuid;

use crate::http::AppState;

#[derive(Serialize, utoipa::ToSchema)]
pub struct NextPost {
    pub post_id: Uuid,
    pub title: String,
    pub image_key: Option<String>,
    pub image_url: Option<String>,
    pub places: Vec<PostPlace>,
    pub time: LocalTime,
    pub is_due: bool,
    pub is_article: bool,
}

fn build_next(post: Post, clock: (Tz, DateTime<Utc>)) -> Option<NextPost> {
    let title = post.format_short_title();
    let is_article = post.article.is_some();
    let plan = post.plan?;
    Some(NextPost {
        post_id: post.id,
        is_article,
        title,
        image_key: post.product.image_key,
        image_url: post.product.image_url,
        time: build_local_time(plan.goes_out_at, clock),
        is_due: plan.goes_out_at <= clock.1,
        places: plan.places,
    })
}

pub async fn find_next_post(
    state: &AppState,
    owner: Uuid,
    clock: (Tz, DateTime<Utc>),
) -> Result<Option<NextPost>, DomainError> {
    let posts = &state.marketing.posts.find_service()?.posts;
    let mut rows = posts.list_planned(owner).await?;
    rows.retain(|post| {
        let is_stopped = post.is_held() || post.is_stock_stopped();
        post.state == PostState::Ready && post.plan.is_some() && !is_stopped
    });
    let find_time = |post: &Post| post.plan.as_ref().map(|plan| plan.goes_out_at);
    let next = rows.into_iter().min_by_key(find_time);
    Ok(next.and_then(|post| build_next(post, clock)))
}
