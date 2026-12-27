use chrono::{DateTime, Utc};
use kilat_core::domain::credit::PlanKind;
use kilat_core::domain::error::DomainError;
use serde::Serialize;
use uuid::Uuid;

use super::brand_room::find_first_brand;
use super::AppState;

#[derive(Serialize, utoipa::ToSchema)]
pub struct SharedCredits {
    pub brand_ids: Vec<Uuid>,
    pub credits_left: i64,
    pub ended_plan: Option<PlanKind>,
}

pub async fn list_shared_credits(
    state: &AppState,
    ids: &[Uuid],
    now: DateTime<Utc>,
) -> Result<Vec<SharedCredits>, DomainError> {
    let Some(credits) = state.marketing.credits.as_ref() else {
        return Ok(Vec::new());
    };
    let mut accounts: Vec<(Uuid, Vec<Uuid>)> = Vec::new();
    for id in ids {
        let first = find_first_brand(state, *id).await?;
        match accounts.iter_mut().find(|(known, _)| *known == first) {
            Some((_, brand_ids)) => brand_ids.push(*id),
            None => accounts.push((first, vec![*id])),
        }
    }
    let mut shared = Vec::with_capacity(accounts.len());
    for (first, brand_ids) in accounts {
        let book = credits.load_book(first).await?;
        shared.push(SharedCredits {
            brand_ids,
            credits_left: book.count_left(now),
            ended_plan: book.period.is_over(now).then_some(book.period.plan),
        });
    }
    Ok(shared)
}
