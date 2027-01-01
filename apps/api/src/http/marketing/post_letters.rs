use chrono::{DateTime, Duration, Timelike, Utc};
use kilat_core::application::post_mail::Letter;
use kilat_core::domain::account::Person;
use kilat_core::domain::brand_profile::BrandProfile;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::mail_choice::{DailyReader, DailyTurn, MailKind};
use kilat_core::domain::post_plan::parse_zone;
use kilat_core::infrastructure::secret_token::build_secret_token;
use uuid::Uuid;

use super::late_letters::send_still_mail;
use super::trial_mails::send_end_mails;
use super::week_mails::send_week_mails;
use crate::http::AppState;

#[path = "daily_news.rs"]
pub mod daily_news;

use self::daily_news::{find_morning, load_daily_news, DailyNews};

const REST_HOURS: i64 = 20;
const FIRST_HOUR: u32 = 8;
const LAST_HOUR: u32 = 12;
const TURN_SECONDS: u64 = 600;

pub async fn build_letter(
    state: &AppState,
    (person, brand): (&Person, BrandProfile),
    kind: MailKind,
) -> Result<Letter, DomainError> {
    let accounts = &state.accounts;
    let new_key = build_secret_token();
    let key = accounts.mails.save_mail_key(person.id, &new_key).await?;
    let kind = kind.get_name();
    let build_link = |path: &str| accounts.service.build_page_link(path);
    Ok(Letter {
        to: person.email.clone(),
        brand: brand.details.name,
        site_url: build_link(""),
        stop_page: build_link(&format!("/stop-emails?kind={kind}&code={key}")),
        stop_call: build_link(&format!("/api/v1/mails/stop?kind={kind}&key={key}")),
    })
}

pub fn build_daily_turn(now: DateTime<Utc>) -> DailyTurn {
    let since = now - Duration::hours(REST_HOURS);
    DailyTurn { now, since }
}

pub async fn take_mail_turns(
    state: &AppState,
    (people, now): (Vec<Person>, DateTime<Utc>),
) -> Result<Vec<Person>, DomainError> {
    let mut found = Vec::new();
    for person in people {
        let turn = build_daily_turn(now);
        if state
            .accounts
            .mails
            .take_daily_turn(person.id, turn)
            .await?
        {
            found.push(person);
        }
    }
    Ok(found)
}

pub fn is_morning(brand: &BrandProfile, now: DateTime<Utc>) -> bool {
    let zone = brand.time_zone.as_deref().map(parse_zone);
    let Some(Ok(zone)) = zone else {
        return false;
    };
    (FIRST_HOUR..LAST_HOUR).contains(&now.with_timezone(&zone).hour())
}

pub fn list_workspaces(state: &AppState, reader: &DailyReader) -> Vec<Uuid> {
    let team = state.accounts.catalog_id;
    let team = team.filter(|_| state.accounts.is_team(&reader.person));
    team.map_or_else(|| reader.workspace_ids.clone(), |team| vec![team])
}

async fn send_news_mail(
    state: &AppState,
    (person, main): (&Person, BrandProfile),
    (news, now): (&DailyNews, DateTime<Utc>),
) -> Result<(), DomainError> {
    let letter = build_letter(state, (person, main), MailKind::Daily).await?;
    if let Some(mail) = letter.build_daily_mail((&news.brands, &news.cards), now) {
        state.accounts.service.send_mail(&mail).await?;
        state.accounts.mails.save_post_mail(person.id, now).await?;
    }
    Ok(())
}

async fn send_daily_mail(
    state: &AppState,
    reader: &DailyReader,
    now: DateTime<Utc>,
) -> Result<(), DomainError> {
    let (person, mails) = (&reader.person, &state.accounts.mails);
    let Some(morning) = find_morning(state, reader, now).await? else {
        return Ok(());
    };
    let turn = mails.take_daily_turn(person.id, build_daily_turn(now));
    if !turn.await? {
        return Ok(());
    }
    let news = load_daily_news(state, (person.id, &morning), now).await?;
    if news.has_new_work(person) {
        send_news_mail(state, (person, morning.main), (&news, now)).await?;
    } else {
        send_still_mail(state, (person, &morning.brands), now).await?;
    }
    if news.keys == person.mails.daily_posts {
        return Ok(());
    }
    mails.save_daily_posts(person.id, &news.keys).await
}

pub async fn send_daily_mails(state: &AppState, now: DateTime<Utc>) -> Result<(), DomainError> {
    if !state.accounts.has_mail {
        return Ok(());
    }
    if state.marketing.posts.service.is_some() {
        if let Err(error) = send_end_mails(state, now).await {
            tracing::error!(%error, "The emails after a trial did not start.");
        }
    }
    if state.accounts.catalog_id.is_some() {
        if let Err(error) = send_week_mails(state, now).await {
            tracing::error!(%error, "The Monday emails did not start.");
        }
    }
    let since = build_daily_turn(now).since;
    for reader in state.accounts.mails.list_daily_readers(since).await? {
        if let Err(error) = send_daily_mail(state, &reader, now).await {
            tracing::error!(id = %reader.person.id, %error, "A daily email was not sent.");
        }
    }
    Ok(())
}

pub async fn run_daily_mails(state: &AppState) {
    let mut timer = tokio::time::interval(std::time::Duration::from_secs(TURN_SECONDS));
    timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        timer.tick().await;
        if let Err(error) = send_daily_mails(state, Utc::now()).await {
            tracing::error!(%error, "The daily emails did not start.");
        }
    }
}
