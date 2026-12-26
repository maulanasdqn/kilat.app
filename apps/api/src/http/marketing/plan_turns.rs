use chrono::{DateTime, Duration, Utc};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post_plan::PlanTurn;
use kilat_core::domain::shop::ShopReader;

use super::due_letters::send_due_mail;
use super::due_phones::send_reminder;
use super::post_delivery::send_blog_posts;
use super::post_prices::update_price;
use super::post_review::yes_mails::send_yes_mails;
use crate::http::AppState;

const TURN_SECONDS: u64 = 30;
const LATEST_HOURS: i64 = 24;
const PRICE_HOURS: i64 = 6;
const MAIL_MINUTES: i64 = 10;

pub async fn send_reminders(state: &AppState, now: DateTime<Utc>) -> Result<(), DomainError> {
    let posts = &state.marketing.posts.find_service()?.posts;
    let since = now - Duration::hours(LATEST_HOURS);
    for owned in posts.take_due(PlanTurn::Remind, (since, now)).await? {
        if let Err(error) = send_reminder(state, (&owned, now)).await {
            tracing::error!(id = %owned.post.id, %error, "A reminder was not sent.");
        }
    }
    let until = now - Duration::minutes(MAIL_MINUTES);
    for owned in posts.take_due(PlanTurn::Mail, (since, until)).await? {
        if let Err(error) = send_due_mail(state, (&owned, now)).await {
            tracing::error!(id = %owned.post.id, %error, "A late email was not sent.");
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
        if let Err(error) = send_blog_posts(state, now).await {
            tracing::error!(%error, "The posts for the blogs did not start.");
        }
        if let Err(error) = send_reminders(state, now).await {
            tracing::error!(%error, "The reminders did not start.");
        }
        if let Err(error) = send_yes_mails(state, now).await {
            tracing::error!(%error, "The emails about a yes did not start.");
        }
        if let Err(error) = read_prices(state, now).await {
            tracing::error!(%error, "The prices of the planned posts were not read.");
        }
    }
}
