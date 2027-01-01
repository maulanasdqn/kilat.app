use chrono::{DateTime, Utc};
use kilat_core::application::post_phone::build_phone_message;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::phone::{Phone, PhoneAnswer, PhoneMessage};
use kilat_core::domain::post_plan::OwnedPost;
use uuid::Uuid;

use super::due_letters::{find_due_person, send_due_mail};
use crate::http::AppState;

const MAX_TRIES: usize = 2;

async fn find_brand_name(state: &AppState, workspace_id: Uuid) -> Result<String, DomainError> {
    let brand = state.marketing.brands.find_brand(workspace_id).await?;
    Ok(brand.details.name)
}

async fn send_message(state: &AppState, (phone, message): (&Phone, &PhoneMessage)) -> bool {
    let phones = &state.accounts.phones;
    for _ in 0..MAX_TRIES {
        match phones.sender.send_message(phone, message).await {
            Ok(PhoneAnswer::Sent) => return true,
            Ok(PhoneAnswer::Gone) => {
                if let Err(error) = phones.phones.delete_phone(&phone.address).await {
                    tracing::error!(%error, "An old phone was not removed.");
                }
                return false;
            }
            Err(error) => tracing::warn!(%error, "A phone did not get a reminder."),
        }
    }
    false
}

pub async fn send_to_person(
    state: &AppState,
    (person_id, message): (Uuid, &PhoneMessage),
) -> Result<bool, DomainError> {
    let phones = state.accounts.phones.phones.list_phones(person_id).await?;
    let mut is_sent = false;
    for phone in &phones {
        is_sent |= send_message(state, (phone, message)).await;
    }
    Ok(is_sent)
}

pub async fn find_shown_brand(
    state: &AppState,
    (person_id, workspace_id): (Uuid, Uuid),
) -> Result<String, DomainError> {
    let brands = state.accounts.brands.list_own_brands(person_id).await?;
    if brands.len() > 1 {
        find_brand_name(state, workspace_id).await
    } else {
        Ok(String::new())
    }
}

async fn send_to_phones(state: &AppState, owned: &OwnedPost) -> Result<bool, DomainError> {
    let post = &owned.post;
    let found = find_due_person(state, owned).await?;
    let Some(person_id) = found.filter(|_| !post.list_hand_places().is_empty()) else {
        return Ok(false);
    };
    let brand = find_shown_brand(state, (person_id, owned.workspace_id)).await?;
    let message = build_phone_message(post, &brand);
    send_to_person(state, (person_id, &message)).await
}

pub async fn send_reminder(
    state: &AppState,
    (owned, now): (&OwnedPost, DateTime<Utc>),
) -> Result<(), DomainError> {
    let sent = send_to_phones(state, owned).await;
    let is_sent = sent.unwrap_or_else(|error| {
        tracing::error!(%error, "The reminder on the phone did not start.");
        false
    });
    let due_at = owned.post.plan.as_ref().map(|plan| plan.goes_out_at);
    if let Some(due_at) = due_at.filter(|_| is_sent) {
        let posts = &state.marketing.posts.find_service()?.posts;
        return posts.save_phoned(owned.post.id, due_at).await;
    }
    send_due_mail(state, (owned, now)).await
}
