use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::credit::PlanKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum EndReason {
    HighPrice,
    LittleUse,
    WeakPosts,
    MissingPart,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanEnd {
    pub workspace_id: Uuid,
    pub plan: PlanKind,
    pub reason: EndReason,
    pub chosen_at: DateTime<Utc>,
}
