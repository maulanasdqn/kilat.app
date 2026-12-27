use chrono::{DateTime, Utc};
use kilat_core::application::post_mail::Letter;
use kilat_core::domain::account::MemberRole;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::mail_choice::MailKind;
use kilat_core::domain::mail_port::Mail;
use kilat_core::domain::post_plan::OwnedPost;
use uuid::Uuid;

use super::post_letters::build_letter;
use crate::http::AppState;

pub(super) async fn find_due_person(
    state: &AppState,
    owned: &OwnedPost,
) -> Result<Option<Uuid>, DomainError> {
    let plan = owned.post.plan.as_ref();
    let stop = owned.post.stock_stop.as_ref();
    let person_id = plan.and_then(|plan| plan.planned_by);
    let Some(person_id) = person_id.or(stop.and_then(|stop| stop.person_id)) else {
        return Ok(None);
    };
    let accounts = &state.accounts;
    let brands = accounts.brands.list_own_brands(person_id).await?;
    if brands.contains(&owned.workspace_id) {
        return Ok(Some(person_id));
    }
    let people = accounts.service.list_team(owned.workspace_id).await?;
    let mut owners = people.iter().filter(|row| row.role == MemberRole::Owner);
    Ok(owners.next().map(|row| row.id))
}

async fn send_post_mail(
    state: &AppState,
    (person_id, mail): (Uuid, Option<Mail>),
    now: DateTime<Utc>,
) -> Result<(), DomainError> {
    let Some(mail) = mail else {
        return Ok(());
    };
    state.accounts.service.send_mail(&mail).await?;
    state.accounts.mails.save_post_mail(person_id, now).await
}

pub async fn send_due_mail(
    state: &AppState,
    (owned, now): (&OwnedPost, DateTime<Utc>),
) -> Result<(), DomainError> {
    let has_work = !owned.post.list_hand_places().is_empty() || owned.post.is_stopped();
    if !(state.accounts.has_mail && has_work) {
        return Ok(());
    }
    let Some(person_id) = find_due_person(state, owned).await? else {
        return Ok(());
    };
    let letter = load_due_letter(state, owned, person_id).await?;
    let mail = letter.and_then(|letter| letter.build_due_mail(&owned.post, now));
    send_post_mail(state, (person_id, mail), now).await
}

pub async fn send_stopped_mail(
    state: &AppState,
    (owned, now): (&OwnedPost, DateTime<Utc>),
) -> Result<(), DomainError> {
    if !state.accounts.has_mail {
        return Ok(());
    }
    let Some(person_id) = find_due_person(state, owned).await? else {
        return Ok(());
    };
    let letter = load_due_letter(state, owned, person_id).await?;
    let mail = letter.and_then(|letter| letter.build_stopped_mail(&owned.post, now));
    send_post_mail(state, (person_id, mail), now).await
}

pub async fn send_back_mail(
    state: &AppState,
    (owned, now): (&OwnedPost, DateTime<Utc>),
) -> Result<(), DomainError> {
    if !state.accounts.has_mail {
        return Ok(());
    }
    let Some(person_id) = find_due_person(state, owned).await? else {
        return Ok(());
    };
    let letter = load_due_letter(state, owned, person_id).await?;
    let mail = letter.map(|letter| letter.build_back_mail(&owned.post));
    send_post_mail(state, (person_id, mail), now).await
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
