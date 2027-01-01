use chrono::{DateTime, Duration, Utc};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post_plan::PlanTurn;
use tokio::time::{interval, Interval, MissedTickBehavior};

use super::due_letters::send_due_mail;
use super::due_phones::send_reminder;
use super::post_delivery::send_blog_posts;
use super::post_prices::stock_stops::{read_planned, read_waiting};
use super::post_review::yes_mails::send_yes_mails;
use crate::http::AppState;

#[path = "search_news.rs"]
mod search_news;

pub use search_news::send_search_news;

const TURN_SECONDS: u64 = 30;
const LOOK_TURNS: u64 = 20;
const LATEST_HOURS: i64 = 24;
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

fn start_timer() -> Interval {
    let mut timer = interval(std::time::Duration::from_secs(TURN_SECONDS));
    timer.set_missed_tick_behavior(MissedTickBehavior::Delay);
    timer
}

async fn run_shop_reads(state: &AppState) {
    let mut timer = start_timer();
    for turn in 0_u64.. {
        timer.tick().await;
        let now = Utc::now();
        if let Err(error) = read_planned(state, now).await {
            tracing::error!(%error, "The shops of the planned posts were not read.");
        }
        if !turn.is_multiple_of(LOOK_TURNS) {
            continue;
        }
        if let Err(error) = read_waiting(state, now).await {
            tracing::error!(%error, "The shops of the waiting posts were not read.");
        }
    }
}

async fn run_sends(state: &AppState) {
    let mut timer = start_timer();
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
        if let Err(error) = send_search_news(state, now).await {
            tracing::error!(%error, "The messages about searches did not start.");
        }
    }
}

pub async fn run_plan_turns(state: &AppState) {
    if state.marketing.posts.service.is_none() {
        return;
    }
    tokio::join!(run_shop_reads(state), run_sends(state));
}
