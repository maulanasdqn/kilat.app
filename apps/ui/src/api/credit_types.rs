use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanKind {
    Trial,
    Starter,
    Pro,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkKind {
    Post,
    Video,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct WorkCredits {
    pub work: WorkKind,
    pub count: i64,
    pub credits: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PlanView {
    pub plan: PlanKind,
    pub ends_at: String,
    pub is_over: bool,
    pub granted: i64,
    pub credits_left: i64,
    pub posts_left: i64,
    pub work: Vec<WorkCredits>,
}
