use serde::Deserialize;

use crate::api::allowance_types::WriteStop;
use crate::api::plan_types::PlanTime;
use crate::api::plan_types::PostPlace;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FewReason {
    Waiting,
    Credits,
    TrialOver,
    PlanOver,
    Ideas,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct WeeklyEnd {
    pub wanted: usize,
    pub made: usize,
    pub reason: Option<FewReason>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct CreditNext {
    pub can_add: bool,
    #[serde(default)]
    pub has_open_bill: bool,
    #[serde(default)]
    pub opens_at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct WeeklyPosts {
    pub is_on: bool,
    pub count: usize,
    pub most: usize,
    pub places: Vec<PostPlace>,
    pub next: PlanTime,
    pub post_credits: Option<i64>,
    pub posts_left: usize,
    #[serde(flatten)]
    pub next_credits: CreditNext,
    pub ideas: usize,
    pub stop: Option<WriteStop>,
    pub can_remind: bool,
    pub clean_posts: usize,
    pub clean_wanted: usize,
    pub last: Option<WeeklyEnd>,
}

impl WeeklyPosts {
    pub fn is_plan_over(&self) -> bool {
        matches!(self.stop, Some(WriteStop::TrialOver | WriteStop::PlanOver))
    }
}
