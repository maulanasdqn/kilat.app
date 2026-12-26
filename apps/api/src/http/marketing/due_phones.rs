use chrono::{DateTime, Utc};
use kilat_core::application::post_phone::build_phone_message;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::phone::{Phone, PhoneAnswer, PhoneMessage};
use kilat_core::domain::post_plan::OwnedPost;
use uuid::Uuid;

use super::due_letters::send_due_mail;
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

async fn send_to_phones(state: &AppState, owned: &OwnedPost) -> Result<bool, DomainError> {
    let post = &owned.post;
    let planned_by = post.plan.as_ref().and_then(|plan| plan.planned_by);
    let Some(person_id) = planned_by.filter(|_| !post.list_hand_places().is_empty()) else {
        return Ok(false);
    };
    let phones = state.accounts.phones.phones.list_phones(person_id).await?;
    let brands = state.accounts.brands.list_own_brands(person_id).await?;
    if phones.is_empty() || !brands.contains(&owned.workspace_id) {
        return Ok(false);
    }
    let brand = if brands.len() > 1 {
        find_brand_name(state, owned.workspace_id).await?
    } else {
        String::new()
    };
    let message = build_phone_message(post, &brand);
    let mut is_sent = false;
    for phone in &phones {
        is_sent |= send_message(state, (phone, &message)).await;
    }
    Ok(is_sent)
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
