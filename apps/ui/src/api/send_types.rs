use serde::Deserialize;

use crate::api::plan_types::PostPlace;
use crate::api::plan_types::PostPlan;
use crate::api::post_types::Post;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SendProblem {
    Login,
    Rights,
    Blocked,
    Refused,
    Silent,
    Gone,
    Picture,
    Late,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct SendState {
    #[serde(default)]
    pub is_sending: bool,
    #[serde(default)]
    pub is_late: bool,
    #[serde(default)]
    pub is_missed: bool,
    #[serde(default, rename = "send_problem")]
    pub problem: Option<SendProblem>,
}

impl SendProblem {
    pub fn is_login(self) -> bool {
        matches!(self, Self::Login | Self::Rights)
    }
}

impl Post {
    pub fn list_hand_places(&self) -> Vec<PostPlace> {
        let plan = self.plan.as_ref();
        plan.map(PostPlan::list_hand_places).unwrap_or_default()
    }

    pub fn has_auto_place(&self) -> bool {
        let plan = self.plan.as_ref();
        plan.is_some_and(|plan| !plan.auto_places.is_empty())
    }

    pub fn is_fully_auto(&self) -> bool {
        self.plan.is_some() && self.list_hand_places().is_empty()
    }
}
