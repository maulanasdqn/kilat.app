use std::collections::BTreeMap;

use chrono::{DateTime, Duration, Utc};
use chrono_tz::Tz;
use kilat_core::application::card_mail::GivenCard;
use kilat_core::application::post_mail::Letter;
use kilat_core::domain::card_news::CardNews;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::mail_choice::MailKind;
use kilat_core::domain::post_plan::parse_zone;
use uuid::Uuid;

use super::get_repository;
use super::people::list_people;
use crate::http::marketing::post_letters::build_letter;
use crate::http::AppState;

const WAIT_MINUTES: i64 = 10;
const LATEST_HOURS: i64 = 24;
const TURN_SECONDS: u64 = 30;

async fn load_given(state: &AppState, news: &CardNews) -> Result<Option<GivenCard>, DomainError> {
    let projects = get_repository(state);
    let project = projects.find_project(news.workspace_id, news.project_id);
    let project = project
        .await?
        .filter(|project| project.archived_at.is_none());
    let card = projects.find_card(news.project_id, news.card_id).await?;
    let is_own = |id: Option<Uuid>| id == Some(news.person_id);
    let card = card.filter(|card| is_own(card.fields.person_id));
    let people = list_people(state, news.workspace_id).await?;
    let has_person = people.iter().any(|person| person.id == news.person_id);
    let (Some(project), Some(card), true) = (project, card, has_person) else {
        return Ok(None);
    };
    let mut senders = people.into_iter();
    let from = senders.find(|person| Some(person.id) == news.from_id);
    Ok(Some(GivenCard {
        project,
        card,
        from: from.map(|person| person.email),
    }))
}

async fn send_person_mail(
    state: &AppState,
    rows: Vec<CardNews>,
    now: DateTime<Utc>,
) -> Result<(), DomainError> {
    let Some(first) = rows.first() else {
        return Ok(());
    };
    let found = state.accounts.mails.find_mail_person(first.person_id);
    let person = found
        .await?
        .filter(|person| person.can_get_mail(MailKind::Work));
    let Some(person) = person else {
        return Ok(());
    };
    let brand = state
        .marketing
        .brands
        .find_brand(first.workspace_id)
        .await?;
    let zone = brand.time_zone.as_deref().map(parse_zone);
    let zone = zone.and_then(Result::ok).unwrap_or(Tz::UTC);
    let mut cards = Vec::new();
    for news in &rows {
        cards.extend(load_given(state, news).await?);
    }
    let letter = build_letter(state, (&person, brand), MailKind::Work).await?;
    let letter = Letter {
        brand: String::new(),
        ..letter
    };
    match letter.build_given_mail(&cards, (zone, now)) {
        Some(mail) => state.accounts.service.send_mail(&mail).await,
        None => Ok(()),
    }
}

pub async fn send_work_mails(state: &AppState, now: DateTime<Utc>) -> Result<(), DomainError> {
    if !state.accounts.has_mail {
        return Ok(());
    }
    let projects = get_repository(state);
    let since = now - Duration::hours(LATEST_HOURS);
    let mut people: BTreeMap<Uuid, DateTime<Utc>> = BTreeMap::new();
    for news in projects.list_unsent_news(since).await? {
        let first = people.entry(news.person_id).or_insert(news.created_at);
        *first = news.created_at.min(*first);
    }
    let until = now - Duration::minutes(WAIT_MINUTES);
    for (id, _) in people.into_iter().filter(|(_, first)| *first <= until) {
        let rows = projects.take_unsent_news(id, since).await?;
        if let Err(error) = send_person_mail(state, rows, now).await {
            tracing::error!(%id, %error, "An email about new work was not sent.");
        }
    }
    Ok(())
}

pub async fn run_work_mails(state: &AppState) {
    let mut timer = tokio::time::interval(std::time::Duration::from_secs(TURN_SECONDS));
    timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        timer.tick().await;
        if let Err(error) = send_work_mails(state, Utc::now()).await {
            tracing::error!(%error, "The emails about new work did not start.");
        }
    }
}
