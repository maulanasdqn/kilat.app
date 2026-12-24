use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Datelike, Days, Months, NaiveDate, Utc};
use kilat_core::application::post_service::PostService;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::source_search::format_month;
use serde::Serialize;
use uuid::Uuid;

use crate::http::AppState;

const WRITER_CLOSED: &str = "kilat cannot write posts yet.";
const TRIES_PER_POST: i64 = 2;
const NOTE_PERCENT: i64 = 80;
const PERCENT: i64 = 100;

pub struct PostSetup {
    pub service: Option<Arc<PostService>>,
    pub monthly_total: i64,
    pub monthly_posts: i64,
    pub max_changes: i64,
    pub price_timeout: Duration,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Allowance {
    pub posts_left: i64,
    pub monthly_posts: i64,
    pub opens_on: NaiveDate,
    pub is_closed: bool,
}

impl PostSetup {
    pub fn find_service(&self) -> Result<&Arc<PostService>, DomainError> {
        let service = self.service.as_ref();
        service.ok_or_else(|| DomainError::NotConfigured(WRITER_CLOSED.to_string()))
    }
}

fn build_total_key() -> String {
    format!("posts:{}", format_month(Utc::now()))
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
    let slots = &state.marketing.brand_state.searches;
    let total = slots.count_slots(&build_total_key()).await?;
    Ok(Allowance {
        is_closed: total >= setup.monthly_total,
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

fn build_closed_error(allowance: &Allowance) -> DomainError {
    let rest = match allowance.posts_left {
        1 => "Your post stays yours.".to_string(),
        count => format!("Your {count} posts stay yours."),
    };
    DomainError::QuotaExceeded(format!("kilat cannot write new posts now. {rest}"))
}

async fn send_limit_note(state: &AppState) -> Result<(), DomainError> {
    let total = state.marketing.posts.monthly_total;
    let slots = &state.marketing.brand_state.searches;
    let key = build_total_key();
    let count = slots.count_slots(&key).await?;
    let is_near = count * PERCENT >= total * NOTE_PERCENT;
    if !is_near || !slots.try_take_slot(&format!("{key}:note"), 1).await? {
        return Ok(());
    }
    tracing::warn!(
        count,
        total,
        "The posts of all customers are near the limit."
    );
    let text = format!(
        "Customers used {count} of {total} new posts this month.\n\n\
         At {total}, kilat writes no new posts until the next month.\n\
         POST_MONTHLY_LIMIT sets this number."
    );
    let accounts = &state.accounts;
    for email in &accounts.team_emails {
        accounts.service.send_note(email, &text).await?;
    }
    Ok(())
}

pub async fn take_post_slot(state: &AppState, workspace_id: Uuid) -> Result<(), DomainError> {
    let allowance = load_allowance(state, workspace_id).await?;
    let setup = &state.marketing.posts;
    let slots = &state.marketing.brand_state.searches;
    let month = format_month(Utc::now());
    let own_key = format!("posts:{workspace_id}:{month}");
    let own_limit = setup.monthly_posts * TRIES_PER_POST;
    if allowance.posts_left == 0 {
        return Err(build_full_error(&allowance));
    }
    if allowance.is_closed {
        return Err(build_closed_error(&allowance));
    }
    if !slots.try_take_slot(&own_key, own_limit).await? {
        return Err(build_full_error(&allowance));
    }
    let total_key = build_total_key();
    if !slots.try_take_slot(&total_key, setup.monthly_total).await? {
        return Err(build_closed_error(&allowance));
    }
    if let Err(error) = send_limit_note(state).await {
        tracing::error!(%error, "The note about the limit was not sent.");
    }
    Ok(())
}
