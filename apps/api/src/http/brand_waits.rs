use chrono::{DateTime, Utc};
use kilat_core::domain::error::DomainError;
use serde::Serialize;
use uuid::Uuid;

use crate::http::marketing::post_plans::format_brand_day;
use crate::http::AppState;

#[derive(Serialize, utoipa::ToSchema)]
pub struct BrandWaitView {
    pub day: String,
    pub has_started: bool,
}

pub async fn load_wait(
    state: &AppState,
    id: Uuid,
    now: DateTime<Utc>,
) -> Result<Option<BrandWaitView>, DomainError> {
    let from = state.accounts.waits.find_brand_wait(id).await?;
    let Some(from) = from else {
        return Ok(None);
    };
    Ok(Some(BrandWaitView {
        day: format_brand_day(state, (id, from)).await?,
        has_started: from <= now,
    }))
}
