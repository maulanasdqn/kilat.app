use chrono::{DateTime, Utc};
use kilat_core::application::empty_week_mail::EmptyWeek;
use kilat_core::domain::account::{MemberRole, Person};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::mail_choice::MailKind;
use kilat_core::domain::post_plan::parse_zone;
use kilat_core::domain::post_review::list_open_posts;
use kilat_core::domain::weekly_posts::{FewReason, WeeklyEnd};
use uuid::Uuid;

use crate::http::access::WorkspaceMember;
use crate::http::marketing::brand_follows::has_follow_room;
use crate::http::marketing::idea_wait::load_idea_wait;
use crate::http::marketing::post_letters::{build_letter, take_mail_turns};
use crate::http::marketing::post_setup::load_allowance;
use crate::http::AppState;

async fn find_role(
    state: &AppState,
    (workspace_id, person_id): (Uuid, Uuid),
) -> Result<MemberRole, DomainError> {
    let owners = state.accounts.mails.list_owners(workspace_id).await?;
    let is_owner = owners.iter().any(|owner| owner.id == person_id);
    Ok(if is_owner {
        MemberRole::Owner
    } else {
        MemberRole::Editor
    })
}

async fn try_send(
    state: &AppState,
    (person, member): (&Person, &WorkspaceMember),
    (reason, now): (FewReason, DateTime<Utc>),
) -> Result<(), DomainError> {
    let workspace_id = member.workspace_id;
    let posts = &state.marketing.posts.find_service()?.posts;
    let waiting = list_open_posts(posts.list_posts(workspace_id).await?, now);
    let brand = state.marketing.brands.find_brand(workspace_id).await?;
    let zone = brand.time_zone.as_deref().map(parse_zone).transpose()?;
    let zone = zone.unwrap_or_default();
    let letter = build_letter(state, (person, brand), MailKind::Due).await?;
    let allowance = load_allowance(state, member).await?;
    let wait = load_idea_wait(state, member, &allowance).await?;
    let mail = letter.build_empty_mail(&EmptyWeek {
        workspace_id,
        role: find_role(state, (workspace_id, person.id)).await?,
        reason,
        can_add: wait.can_add(),
        can_follow: has_follow_room(state, member).await?,
        has_open_bill: wait.has_open_bill,
        opens_at: wait.opens_at.map(|day| day.with_timezone(&zone)),
        waiting: &waiting,
    });
    take_mail_turns(state, (vec![person.clone()], now)).await?;
    state.accounts.service.send_mail(&mail).await?;
    state.accounts.mails.save_post_mail(person.id, now).await
}

pub async fn send_empty_mail(
    state: &AppState,
    member: &WorkspaceMember,
    (end, now): (WeeklyEnd, DateTime<Utc>),
) {
    let (Some(person_id), Some(reason)) = (member.person_id, end.reason) else {
        return;
    };
    if !state.accounts.has_mail {
        return;
    }
    let id = member.workspace_id;
    let sent = match state.accounts.mails.find_mail_person(person_id).await {
        Ok(Some(person)) if person.can_get_mail(MailKind::Due) => {
            try_send(state, (&person, member), (reason, now)).await
        }
        found => found.map(|_| ()),
    };
    if let Err(error) = sent {
        tracing::error!(%id, %error, "The email about a week with no posts was not sent.");
    }
}
