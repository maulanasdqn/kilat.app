use serde::Deserialize;
use serde::Serialize;

use crate::api::own_brand_types::OpenBrand;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Person {
    pub email: String,
    pub is_confirmed: bool,
    pub is_team: bool,
    #[serde(default)]
    pub has_new_brand: bool,
    #[serde(default)]
    pub left_until: Option<String>,
    #[serde(flatten)]
    pub features: OpenFeatures,
    #[serde(flatten)]
    pub brand: OpenBrand,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct OpenFeatures {
    pub can_write: bool,
    pub has_plan: bool,
    pub is_owner: bool,
    pub plan_end: Option<PlanEnd>,
    pub move_visit: Option<MoveVisit>,
    pub questions: SourceState,
    pub discord: SourceState,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceState {
    Open,
    #[default]
    #[serde(other)]
    Closed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanEnd {
    New,
    Seen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MoveVisit {
    New,
    Seen,
}

#[derive(Clone, PartialEq, Serialize)]
pub struct Credentials {
    pub email: String,
    pub password: String,
}

#[derive(Clone, PartialEq, Serialize)]
pub struct EmailRequest {
    pub email: String,
}

#[derive(Clone, PartialEq, Serialize)]
pub struct LinkRequest {
    pub token: String,
}

#[derive(Clone, PartialEq, Serialize)]
pub struct NewPasswordRequest {
    pub token: String,
    pub password: String,
}

impl Person {
    pub fn has_questions(&self) -> bool {
        self.features.questions == SourceState::Open
    }

    pub fn has_discord(&self) -> bool {
        self.features.discord == SourceState::Open
    }
}
