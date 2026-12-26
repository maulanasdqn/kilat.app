use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};
use kilat_core::domain::buyer_question::{find_oldest_question, LookState, QuestionTopic};
use kilat_core::domain::daily_search::find_awake_start;
use kilat_core::domain::error::DomainError;
use uuid::Uuid;

use crate::http::AppState;

const TURN_SECONDS: u64 = 600;
const WORKSPACE_LOOKS: i64 = 12;
const FIRST_LOOKS: i64 = 20;

fn count_night_looks(daily_looks: i64) -> i64 {
    daily_looks - FIRST_LOOKS.min(daily_looks / 4)
}

pub(super) async fn try_take_look(
    state: &AppState,
    topic: &QuestionTopic,
    limit: i64,
) -> Result<bool, DomainError> {
    let setup = &state.marketing.questions;
    let service = setup.find_service()?;
    let now = Utc::now();
    if !service.questions.try_start_look(topic, now).await? {
        return Ok(false);
    }
    let slots = &state.marketing.brand_state.searches;
    let key = format!("questions:{}", now.date_naive());
    if slots.try_take_slot(&key, limit).await? {
        return Ok(true);
    }
    let waiting = LookState::Waiting;
    service.questions.save_look(topic, waiting.into()).await?;
    Ok(false)
}

pub(super) async fn has_due_look(
    state: &AppState,
    topic: &QuestionTopic,
) -> Result<bool, DomainError> {
    let questions = &state.marketing.questions.find_service()?.questions;
    let looks = questions.list_looks(std::slice::from_ref(topic)).await?;
    Ok(looks.iter().all(|look| look.is_due(Utc::now())))
}

pub(super) async fn take_own_slot(
    state: &AppState,
    workspace_id: Uuid,
) -> Result<bool, DomainError> {
    let slots = &state.marketing.brand_state.searches;
    let key = format!("{workspace_id}:questions:{}", Utc::now().date_naive());
    slots.try_take_slot(&key, WORKSPACE_LOOKS).await
}

pub async fn start_first_looks(
    state: &Arc<AppState>,
    workspace_id: Uuid,
    topics: &[QuestionTopic],
) -> Result<(), DomainError> {
    let service = state.marketing.questions.find_service()?;
    let daily = state.marketing.questions.daily_looks;
    for topic in topics {
        if !has_due_look(state, topic).await?
            || !take_own_slot(state, workspace_id).await?
            || !try_take_look(state, topic, daily).await?
        {
            continue;
        }
        let (service, topic) = (service.clone(), topic.clone());
        tokio::spawn(async move {
            if let Err(error) = service.run_look(&topic).await {
                tracing::error!(%error, "A look for questions was not saved.");
            }
        });
    }
    Ok(())
}

pub async fn run_question_turn(state: &AppState, now: DateTime<Utc>) -> Result<(), DomainError> {
    let service = state.marketing.questions.find_service()?;
    let limit = count_night_looks(state.marketing.questions.daily_looks);
    let brands = &state.marketing.brands;
    let mut known = HashSet::new();
    for brand in brands.list_watched(find_awake_start(now)).await? {
        for topic in brand.list_question_topics() {
            if known.insert(topic.clone()) && try_take_look(state, &topic, limit).await? {
                service.run_look(&topic).await?;
            }
        }
    }
    let oldest = find_oldest_question(now);
    service.own.delete_old_topics(oldest).await?;
    service.questions.delete_old_questions(oldest).await
}

pub async fn run_question_looks(state: &AppState) {
    if state.marketing.questions.service.is_none() {
        return;
    }
    let mut timer = tokio::time::interval(Duration::from_secs(TURN_SECONDS));
    timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        timer.tick().await;
        if let Err(error) = run_question_turn(state, Utc::now()).await {
            tracing::error!(%error, "The nightly look for questions stopped.");
        }
    }
}
