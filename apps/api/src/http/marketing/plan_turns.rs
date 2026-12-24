use chrono::{DateTime, Duration, Utc};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::mail_port::Mail;
use kilat_core::domain::post_calendar::join_place_names;
use kilat_core::domain::post_plan::{OwnedPost, PlanTurn};
use kilat_core::domain::shop::ShopReader;

use super::post_plans::build_page_path;
use super::post_prices::update_price;
use crate::http::AppState;

const TURN_SECONDS: u64 = 30;
const LATEST_HOURS: i64 = 24;
const PRICE_HOURS: i64 = 6;

fn build_reminder(state: &AppState, (owned, now): (&OwnedPost, DateTime<Utc>)) -> Option<Mail> {
    let post = &owned.post;
    let plan = post.plan.as_ref()?;
    let to = plan.remind_to.clone()?;
    let places = join_place_names(&plan.places);
    let service = &state.accounts.service;
    let link = service.build_page_link(&build_page_path(post.id));
    let action = if post.claims.is_empty() {
        "Open this link on your phone. It has your picture and your words:"
    } else {
        "A sentence in this post needs you first. Open this link:"
    };
    let local = plan.build_local(now);
    Some(Mail {
        to,
        subject: format!("Time to post on {places}"),
        text: format!(
            "It is {} in {}.\n\n{}\n\n{action}\n{link}\n",
            plan.format_clock(),
            local.zone_name,
            post.words.first_line
        ),
    })
}

pub async fn send_reminders(state: &AppState, now: DateTime<Utc>) -> Result<(), DomainError> {
    if !state.accounts.has_mail {
        return Ok(());
    }
    let posts = &state.marketing.posts.find_service()?.posts;
    let since = now - Duration::hours(LATEST_HOURS);
    for owned in posts.take_due(PlanTurn::Remind, (since, now)).await? {
        let Some(mail) = build_reminder(state, (&owned, now)) else {
            continue;
        };
        if let Err(error) = state.accounts.service.send_mail(&mail).await {
            tracing::error!(id = %owned.post.id, %error, "A reminder was not sent.");
        }
    }
    Ok(())
}

pub async fn read_prices(state: &AppState, now: DateTime<Utc>) -> Result<(), DomainError> {
    let Some(catalog_id) = state.accounts.catalog_id else {
        return Ok(());
    };
    let posts = &state.marketing.posts.find_service()?.posts;
    let until = now + Duration::hours(PRICE_HOURS);
    for owned in posts.take_due(PlanTurn::ReadPrice, (now, until)).await? {
        if !owned.post.is_price_old(now) {
            continue;
        }
        let reader = ShopReader {
            catalog_id,
            workspace_id: owned.workspace_id,
        };
        let id = owned.post.id;
        if let Err(error) = update_price(state, reader, (owned.post, false)).await {
            tracing::error!(%id, %error, "The price of a planned post was not read.");
        }
    }
    Ok(())
}

pub async fn run_plan_turns(state: &AppState) {
    if state.marketing.posts.service.is_none() {
        return;
    }
    let mut timer = tokio::time::interval(std::time::Duration::from_secs(TURN_SECONDS));
    timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        timer.tick().await;
        let now = Utc::now();
        if let Err(error) = send_reminders(state, now).await {
            tracing::error!(%error, "The reminders did not start.");
        }
        if let Err(error) = read_prices(state, now).await {
            tracing::error!(%error, "The prices of the planned posts were not read.");
        }
    }
}
