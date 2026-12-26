use chrono::{DateTime, Utc};
use kilat_core::application::post_mail::Letter;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::mail_choice::MailKind;
use kilat_core::domain::mail_port::Mail;
use kilat_core::domain::post_plan::OwnedPost;
use uuid::Uuid;

use super::post_letters::build_letter;
use crate::http::AppState;

async fn send_post_mail(
    state: &AppState,
    (owned, mail): (&OwnedPost, Option<Mail>),
    now: DateTime<Utc>,
) -> Result<(), DomainError> {
    let planned_by = owned.post.plan.as_ref().and_then(|plan| plan.planned_by);
    let (Some(mail), Some(person_id)) = (mail, planned_by) else {
        return Ok(());
    };
    state.accounts.service.send_mail(&mail).await?;
    state.accounts.mails.save_post_mail(person_id, now).await
}

pub async fn send_due_mail(
    state: &AppState,
    (owned, now): (&OwnedPost, DateTime<Utc>),
) -> Result<(), DomainError> {
    let has_work = !owned.post.list_hand_places().is_empty() || owned.post.has_open_claim();
    if !(state.accounts.has_mail && has_work) {
        return Ok(());
    }
    let letter = load_plan_letter(state, owned).await?;
    let mail = letter.and_then(|letter| letter.build_due_mail(&owned.post, now));
    send_post_mail(state, (owned, mail), now).await
}

pub async fn send_stopped_mail(
    state: &AppState,
    (owned, now): (&OwnedPost, DateTime<Utc>),
) -> Result<(), DomainError> {
    if !state.accounts.has_mail {
        return Ok(());
    }
    let letter = load_plan_letter(state, owned).await?;
    let mail = letter.and_then(|letter| letter.build_stopped_mail(&owned.post, now));
    send_post_mail(state, (owned, mail), now).await
}

async fn load_plan_letter(
    state: &AppState,
    owned: &OwnedPost,
) -> Result<Option<Letter>, DomainError> {
    let plan = owned.post.plan.as_ref();
    match plan.and_then(|plan| plan.planned_by) {
        Some(person_id) => load_due_letter(state, owned, person_id).await,
        None => Ok(None),
    }
}

pub async fn load_due_letter(
    state: &AppState,
    owned: &OwnedPost,
    person_id: Uuid,
) -> Result<Option<Letter>, DomainError> {
    let found = state.accounts.mails.find_mail_person(person_id).await?;
    let Some(person) = found.filter(|person| person.can_get_mail(MailKind::Due)) else {
        return Ok(None);
    };
    let brand = state.marketing.brands.find_brand(owned.workspace_id);
    let letter = build_letter(state, (&person, brand.await?), MailKind::Due).await?;
    Ok(Some(letter))
}
