use std::sync::Arc;
use std::time::Duration as WaitTime;

use chrono::{DateTime, Datelike, Days, Duration, Months, NaiveDate, Utc};
use kilat_core::application::post_service::PostService;
use kilat_core::domain::article::ARTICLE_MINUTES;
use kilat_core::domain::credit::WorkKind;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::WRITE_MINUTES;
use kilat_core::domain::source_search::format_month;
use uuid::Uuid;

use super::credits::{find_credits, save_work_end};
use super::post_allowance::{Allowance, CreditLine};
use super::write_stop::{count_free_posts, find_write_stop, WriteStop, CONFIRM_FIRST};
use crate::http::access::WorkspaceMember;
use crate::http::AppState;

const WRITER_CLOSED: &str = "kilat cannot write posts yet.";
const ARTICLES_CLOSED: &str = "kilat cannot write articles yet.";
const TRIES_PER_POST: i64 = 2;
const NOTE_PERCENT: i64 = 80;
const PERCENT: i64 = 100;

pub struct PostSetup {
    pub service: Option<Arc<PostService>>,
    pub monthly_total: i64,
    pub monthly_posts: i64,
    pub max_changes: i64,
    pub has_articles: bool,
    pub price_timeout: WaitTime,
    pub batch_wait: WaitTime,
}

impl PostSetup {
    pub fn find_service(&self) -> Result<&Arc<PostService>, DomainError> {
        let service = self.service.as_ref();
        service.ok_or_else(|| DomainError::NotConfigured(WRITER_CLOSED.to_string()))
    }

    pub fn validate_work(&self, is_article: bool) -> Result<WorkKind, DomainError> {
        match (is_article, self.has_articles) {
            (false, _) => Ok(WorkKind::Post),
            (true, true) => Ok(WorkKind::Article),
            (true, false) => Err(DomainError::NotConfigured(ARTICLES_CLOSED.to_string())),
        }
    }
}

fn build_total_key() -> String {
    format!("posts:{}", format_month(Utc::now()))
}

fn find_month_start(now: DateTime<Utc>) -> NaiveDate {
    let today = now.date_naive();
    today - Days::new(u64::from(today.day0()))
}

async fn is_total_full(state: &AppState) -> Result<bool, DomainError> {
    let slots = &state.marketing.brand_state.searches;
    let total = slots.count_slots(&build_total_key()).await?;
    Ok(total >= state.marketing.posts.monthly_total)
}

async fn load_month_allowance(
    state: &AppState,
    workspace_id: Uuid,
) -> Result<Allowance, DomainError> {
    let setup = &state.marketing.posts;
    let start = find_month_start(Utc::now());
    let since = start.and_time(chrono::NaiveTime::MIN).and_utc();
    let posts = &setup.find_service()?.posts;
    let count = posts.count_posts(workspace_id, since).await?;
    Ok(Allowance {
        is_closed: is_total_full(state).await?,
        posts_left: (setup.monthly_posts - count).max(0),
        monthly_posts: setup.monthly_posts,
        opens_on: start + Months::new(1),
        credits: None,
        has_articles: setup.has_articles,
    })
}

pub async fn load_allowance(
    state: &AppState,
    member: &WorkspaceMember,
) -> Result<Allowance, DomainError> {
    let Some(credits) = find_credits(state, member) else {
        return load_month_allowance(state, member.workspace_id).await;
    };
    state.marketing.posts.find_service()?;
    let plan = credits.load_view(member.workspace_id).await?;
    let needs_email = state.accounts.has_mail && !member.is_confirmed;
    Ok(Allowance {
        is_closed: is_total_full(state).await?,
        posts_left: plan.posts_left,
        monthly_posts: plan.granted / plan.post_credits.max(1),
        opens_on: plan.ends_at.date_naive(),
        has_articles: state.marketing.posts.has_articles,
        credits: Some(CreditLine {
            post: plan.post_credits,
            carousel: credits.rules.carousel,
            article: credits.rules.article,
            left: plan.credits_left,
            can_pay: plan.can_pay && member.validate_owner().is_ok(),
            stop: find_write_stop(&plan, needs_email),
            free_posts: count_free_posts(&plan, needs_email),
        }),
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

async fn take_month_slots(
    state: &AppState,
    member: &WorkspaceMember,
    allowance: &Allowance,
) -> Result<(), DomainError> {
    let setup = &state.marketing.posts;
    let slots = &state.marketing.brand_state.searches;
    let month = format_month(Utc::now());
    let own_key = format!("posts:{}:{month}", member.workspace_id);
    let own_limit = setup.monthly_posts * TRIES_PER_POST;
    if !slots.try_take_slot(&own_key, own_limit).await? {
        return Err(build_full_error(allowance));
    }
    let total_key = build_total_key();
    if !slots.try_take_slot(&total_key, setup.monthly_total).await? {
        return Err(build_closed_error(allowance));
    }
    if let Err(error) = send_limit_note(state).await {
        tracing::error!(%error, "The note about the limit was not sent.");
    }
    Ok(())
}

pub async fn take_post_slot(
    state: &AppState,
    member: &WorkspaceMember,
    is_article: bool,
) -> Result<Option<Uuid>, DomainError> {
    let work = state.marketing.posts.validate_work(is_article)?;
    take_work_slot(state, member, work).await
}

pub async fn take_work_slot(
    state: &AppState,
    member: &WorkspaceMember,
    work: WorkKind,
) -> Result<Option<Uuid>, DomainError> {
    let allowance = load_allowance(state, member).await?;
    if allowance.is_closed && allowance.posts_left > 0 {
        return Err(build_closed_error(&allowance));
    }
    let Some(credits) = find_credits(state, member) else {
        if allowance.posts_left == 0 {
            return Err(build_full_error(&allowance));
        }
        take_month_slots(state, member, &allowance).await?;
        return Ok(None);
    };
    let stop = allowance.credits.as_ref().and_then(|line| line.stop);
    if stop == Some(WriteStop::Email) {
        return Err(DomainError::QuotaExceeded(CONFIRM_FIRST.to_string()));
    }
    let minutes = match work {
        WorkKind::Article => ARTICLE_MINUTES,
        WorkKind::Carousel => WRITE_MINUTES * 2,
        _ => WRITE_MINUTES,
    };
    let wanted = (work, Duration::minutes(minutes));
    let use_id = credits.take_credits(member.workspace_id, wanted).await?;
    if let Err(error) = take_month_slots(state, member, &allowance).await {
        save_work_end(state, (Some(use_id), false)).await;
        return Err(error);
    }
    Ok(Some(use_id))
}
