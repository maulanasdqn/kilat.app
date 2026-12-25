use chrono::{DateTime, Duration, Utc};
use kilat_core::application::trial_mail::{TrialLetter, FIRST_HOURS, LAST_HOURS};
use kilat_core::domain::brand_profile::BrandProfile;
use kilat_core::domain::credit::{OwnedPeriod, PlanKind};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::mail_choice::MailKind;
use kilat_core::domain::post::PostState;
use kilat_core::domain::post_plan::parse_zone;
use uuid::Uuid;

use super::billing::{get_credits, get_service};
use super::post_letters::{build_letter, is_morning};
use crate::http::brand_room::find_first_brand;
use crate::http::AppState;

const TURN_SECONDS: u64 = 600;

async fn count_posts(state: &AppState, workspace_id: Uuid) -> Result<usize, DomainError> {
    let service = state.marketing.posts.find_service()?;
    let posts = service.posts.list_posts(workspace_id).await?;
    let ready = posts.iter().filter(|post| post.state == PostState::Ready);
    Ok(ready.count())
}

async fn is_turn_open(
    state: &AppState,
    (row, brand): (&OwnedPeriod, &BrandProfile),
    now: DateTime<Utc>,
) -> Result<bool, DomainError> {
    let is_late = brand.time_zone.is_some() && !is_morning(brand, now);
    let slots = &state.marketing.brand_state.searches;
    if is_late || slots.count_slots(&build_key(row)).await? > 0 {
        return Ok(false);
    }
    let open = get_service(state)?.load_open(row.workspace_id).await?;
    Ok(open.is_none())
}

fn build_key(row: &OwnedPeriod) -> String {
    format!("trial-mail:{}", row.period.id)
}

async fn send_trial_mail(
    state: &AppState,
    row: &OwnedPeriod,
    now: DateTime<Utc>,
) -> Result<(), DomainError> {
    let (credits, service, id) = (get_credits(state)?, get_service(state)?, row.workspace_id);
    let brand_id = find_first_brand(state, id).await?;
    let brand = state.marketing.brands.find_brand(brand_id).await?;
    if !is_turn_open(state, (row, &brand), now).await? {
        return Ok(());
    }
    let Some(offer) = service.prices.get_offer(PlanKind::Starter) else {
        return Ok(());
    };
    let zone = brand.time_zone.as_deref().map(parse_zone).transpose()?;
    let posts = count_posts(state, brand_id).await?;
    let people = state.accounts.mails.list_bill_readers(id).await?;
    let slots = &state.marketing.brand_state.searches;
    if people.is_empty() || !slots.try_take_slot(&build_key(row), 1).await? {
        return Ok(());
    }
    let readers = people.iter();
    for person in readers.filter(|person| person.can_get_mail(MailKind::Trial)) {
        let letter = build_letter(state, (person, brand.clone()), MailKind::Trial).await?;
        let trial = TrialLetter {
            letter: &letter,
            zone: zone.unwrap_or_default(),
            posts,
            offer,
            currency: &service.prices.currency,
            post_credits: credits.rules.post,
        };
        let mail = trial.build_mail(&row.period, now);
        state.accounts.service.send_mail(&mail).await?;
    }
    Ok(())
}

pub async fn send_trial_mails(state: &AppState, now: DateTime<Utc>) -> Result<(), DomainError> {
    let span = (
        now + Duration::hours(LAST_HOURS),
        now + Duration::hours(FIRST_HOURS),
    );
    for row in get_credits(state)?.repository.list_trials(span).await? {
        if let Err(error) = send_trial_mail(state, &row, now).await {
            tracing::error!(id = %row.workspace_id, %error, "An email about a trial was not sent.");
        }
    }
    Ok(())
}

pub async fn run_trial_mails(state: &AppState) {
    if !state.accounts.has_mail || get_service(state).is_err() {
        return;
    }
    let mut timer = tokio::time::interval(std::time::Duration::from_secs(TURN_SECONDS));
    timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        timer.tick().await;
        if let Err(error) = send_trial_mails(state, Utc::now()).await {
            tracing::error!(%error, "The emails about trials did not start.");
        }
    }
}
