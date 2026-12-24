use std::sync::Arc;

use chrono::{DateTime, Datelike, Days, Months, NaiveDate, Utc};
use kilat_core::application::post_service::PostService;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::source_search::format_month;
use serde::Serialize;
use uuid::Uuid;

use crate::http::AppState;

const WRITER_CLOSED: &str = "kilat cannot write posts yet.";
const TRIES_PER_POST: i64 = 2;

pub struct PostSetup {
    pub service: Option<Arc<PostService>>,
    pub monthly_total: i64,
    pub monthly_posts: i64,
    pub max_changes: i64,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Allowance {
    pub posts_left: i64,
    pub monthly_posts: i64,
    pub opens_on: NaiveDate,
}

impl PostSetup {
    pub fn find_service(&self) -> Result<&Arc<PostService>, DomainError> {
        let service = self.service.as_ref();
        service.ok_or_else(|| DomainError::NotConfigured(WRITER_CLOSED.to_string()))
    }
}

fn find_month_start(now: DateTime<Utc>) -> NaiveDate {
    let today = now.date_naive();
    today - Days::new(u64::from(today.day0()))
}

pub async fn load_allowance(
    state: &AppState,
    workspace_id: Uuid,
) -> Result<Allowance, DomainError> {
    let setup = &state.marketing.posts;
    let start = find_month_start(Utc::now());
    let since = start.and_time(chrono::NaiveTime::MIN).and_utc();
    let posts = &setup.find_service()?.posts;
    let count = posts.count_posts(workspace_id, since).await?;
    Ok(Allowance {
        posts_left: (setup.monthly_posts - count).max(0),
        monthly_posts: setup.monthly_posts,
        opens_on: start + Months::new(1),
    })
}

fn build_full_error(allowance: &Allowance) -> DomainError {
    let day = allowance.opens_on.format("%B %-d");
    DomainError::QuotaExceeded(format!(
        "No posts are left this month. New posts start on {day}."
    ))
}

pub async fn take_post_slot(state: &AppState, workspace_id: Uuid) -> Result<(), DomainError> {
    let allowance = load_allowance(state, workspace_id).await?;
    let setup = &state.marketing.posts;
    let slots = &state.marketing.brand_state.searches;
    let month = format_month(Utc::now());
    let own_key = format!("posts:{workspace_id}:{month}");
    let own_limit = setup.monthly_posts * TRIES_PER_POST;
    let all_key = format!("posts:{month}");
    let has_slot = allowance.posts_left > 0
        && slots.try_take_slot(&own_key, own_limit).await?
        && slots.try_take_slot(&all_key, setup.monthly_total).await?;
    if has_slot {
        return Ok(());
    }
    Err(build_full_error(&allowance))
}
