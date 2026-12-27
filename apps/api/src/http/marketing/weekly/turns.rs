use std::sync::Arc;

use chrono::{DateTime, NaiveDate, Utc};
use kilat_core::domain::account::Person;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post_batch::{BatchRow, PostBatch};
use kilat_core::domain::post_plan::parse_zone;
use kilat_core::domain::post_review::list_open_posts;
use kilat_core::domain::week_idea::{IdeaSources, WeekIdea};
use kilat_core::domain::weekly_posts::{FewReason, WeeklyEnd, WeeklyPosts, WeeklyRoom};
use uuid::Uuid;

use super::empty_mail::send_empty_mail;
use super::ideas::{find_idea_product, load_sources};
use crate::http::access::WorkspaceMember;
use crate::http::marketing::batch_writer::start_batch_work;
use crate::http::marketing::post_allowance::Allowance;
use crate::http::marketing::post_setup::load_allowance;
use crate::http::marketing::write_stop::WriteStop;
use crate::http::AppState;

const TURN_SECONDS: u64 = 600;

async fn find_starter(
    state: &AppState,
    weekly: &WeeklyPosts,
) -> Result<Option<Person>, DomainError> {
    let accounts = &state.accounts;
    let person = accounts.mails.find_mail_person(weekly.person_id).await?;
    let Some(person) = person.filter(Person::is_confirmed) else {
        return Ok(None);
    };
    let own = accounts.brands.list_own_brands(person.id).await?;
    let is_catalog = accounts.catalog_id == Some(weekly.workspace_id);
    let is_member = own.contains(&weekly.workspace_id) || (is_catalog && accounts.is_team(&person));
    Ok(is_member.then_some(person))
}

async fn find_owner(state: &AppState, workspace_id: Uuid) -> Result<Option<Person>, DomainError> {
    let owners = state.accounts.mails.list_owners(workspace_id).await?;
    Ok(owners.into_iter().find(Person::is_confirmed))
}

pub async fn find_member(
    state: &AppState,
    weekly: &WeeklyPosts,
) -> Result<Option<WorkspaceMember>, DomainError> {
    let person = match find_starter(state, weekly).await? {
        Some(person) => Some(person),
        None => find_owner(state, weekly.workspace_id).await?,
    };
    Ok(person.map(|person| WorkspaceMember::build_absent(&person, weekly.workspace_id, state)))
}

async fn find_monday(
    state: &AppState,
    (weekly, now): (&WeeklyPosts, DateTime<Utc>),
) -> Result<Option<NaiveDate>, DomainError> {
    let id = weekly.workspace_id;
    let brand = state.marketing.brands.find_brand(id).await?;
    let Some(zone) = brand.time_zone else {
        return Ok(None);
    };
    let Some(monday) = weekly.find_turn(parse_zone(&zone)?, now) else {
        return Ok(None);
    };
    let wait = state.accounts.waits.find_brand_wait(id).await?;
    let is_waiting = wait.is_some_and(|from| from <= now);
    Ok((!is_waiting).then_some(monday))
}

fn build_rows(ideas: Vec<WeekIdea>, sources: &IdeaSources) -> Vec<BatchRow> {
    let build = |idea| {
        let product = find_idea_product(sources, &idea);
        BatchRow {
            idea: idea.build_batch_idea(product.as_ref()),
            product,
            ..BatchRow::default()
        }
    };
    ideas.into_iter().map(build).collect()
}

fn build_room(
    allowance: &Allowance,
    (sources, ideas, now): (&IdeaSources, usize, DateTime<Utc>),
) -> WeeklyRoom {
    let stop = allowance.credits.as_ref().and_then(|line| line.stop);
    let left = usize::try_from(allowance.count_open_posts()).unwrap_or_default();
    let has_credits = allowance.credits.is_some() && !allowance.needs_email();
    WeeklyRoom {
        waiting: list_open_posts(sources.posts.clone(), now).len(),
        left: if left > 0 && has_credits {
            usize::MAX
        } else {
            left
        },
        stop: match stop {
            Some(WriteStop::TrialOver) => FewReason::TrialOver,
            Some(WriteStop::PlanOver) => FewReason::PlanOver,
            _ => FewReason::Credits,
        },
        ideas,
        few: sources.find_few_reason(),
    }
}

async fn build_week(
    state: &AppState,
    member: &WorkspaceMember,
    (weekly, monday, now): (&WeeklyPosts, NaiveDate, DateTime<Utc>),
) -> Result<(WeeklyEnd, Vec<BatchRow>), DomainError> {
    let allowance = load_allowance(state, member).await?;
    let loaded = load_sources(state, member).await;
    let (sources, _) = loaded.map_err(|error| error.0)?;
    let mut ideas = sources.list_ready_ideas(now);
    let room = build_room(&allowance, (&sources, ideas.len(), now));
    let end = weekly.build_end(monday, room);
    ideas.truncate(end.made);
    Ok((end, build_rows(ideas, &sources)))
}

async fn start_week(
    state: &Arc<AppState>,
    member: WorkspaceMember,
    (weekly, monday, now): (&WeeklyPosts, NaiveDate, DateTime<Utc>),
) -> Result<bool, DomainError> {
    let id = weekly.workspace_id;
    let posts = &state.marketing.posts.find_service()?.posts;
    let (end, rows) = build_week(state, &member, (weekly, monday, now)).await?;
    if rows.is_empty() {
        posts.save_weekly_end(id, end).await?;
        if weekly.is_news(&end) {
            send_empty_mail(state, &member, (end, now)).await;
        }
        return Ok(true);
    }
    let batch = PostBatch {
        workspace_id: id,
        person_id: member.person_id,
        rows,
        is_open: true,
        moved_at: Utc::now(),
        seen_at: None,
        weekly: Some(end),
    };
    if !posts.start_batch(&batch).await? {
        return Ok(false);
    }
    posts.save_weekly_end(id, end).await?;
    let rows = batch.rows.into_iter().enumerate().collect();
    start_batch_work(state, member, rows);
    Ok(true)
}

async fn start_turn(
    state: &Arc<AppState>,
    (weekly, now): (&WeeklyPosts, DateTime<Utc>),
) -> Result<(), DomainError> {
    let Some(monday) = find_monday(state, (weekly, now)).await? else {
        return Ok(());
    };
    let Some(member) = find_member(state, weekly).await? else {
        return Ok(());
    };
    let posts = &state.marketing.posts.find_service()?.posts;
    if !posts.take_monday(weekly.workspace_id, monday).await? {
        return Ok(());
    }
    let started = start_week(state, member, (weekly, monday, now)).await;
    if !matches!(started, Ok(true)) {
        posts.restore_monday(weekly.workspace_id, monday).await?;
    }
    started.map(|_| ())
}

pub async fn start_weekly_posts(
    state: &Arc<AppState>,
    now: DateTime<Utc>,
) -> Result<(), DomainError> {
    let posts = &state.marketing.posts.find_service()?.posts;
    for weekly in posts.list_weekly().await? {
        if let Err(error) = start_turn(state, (&weekly, now)).await {
            let id = weekly.workspace_id;
            tracing::error!(%id, %error, "The posts of a Monday did not start.");
        }
    }
    Ok(())
}

pub async fn run_weekly_posts(state: &Arc<AppState>) {
    if state.marketing.posts.service.is_none() {
        return;
    }
    let mut timer = tokio::time::interval(std::time::Duration::from_secs(TURN_SECONDS));
    timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        timer.tick().await;
        if let Err(error) = start_weekly_posts(state, Utc::now()).await {
            tracing::error!(%error, "The weekly posts did not start.");
        }
    }
}
